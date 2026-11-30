// Isoliner Scene - сцена Isoliner3D без QGIS.
// Copyright (C) 2026 ООО «Информ++». Лицензия Apache 2.0.
// SPDX-License-Identifier: Apache-2.0

//! Прямая видимость от передатчика над треугольной поверхностью.

use glam::DVec3;
use scene_format::{Indices, Part};

use crate::mesh::hit_triangle;

pub const MAX_RECEIVER_LEVELS: u32 = 12;

struct Triangle {
    points: [DVec3; 3],
    lo: DVec3,
    hi: DVec3,
}

struct Node {
    lo: DVec3,
    hi: DVec3,
    children: Option<Box<[Node; 2]>>,
    len: usize,
}

impl Node {
    fn build(items: &mut [Triangle]) -> Self {
        let (lo, hi) = items.iter().fold(
            (DVec3::splat(f64::INFINITY), DVec3::splat(f64::NEG_INFINITY)),
            |(lo, hi), t| (lo.min(t.lo), hi.max(t.hi)),
        );
        let len = items.len();
        let children = if len <= 12 {
            None
        } else {
            let span = hi - lo;
            let axis = if span.x >= span.y { 0 } else { 1 };
            let center = |t: &Triangle| t.lo[axis] + t.hi[axis];
            items.select_nth_unstable_by(len / 2, |a, b| center(a).total_cmp(&center(b)));
            let (left, right) = items.split_at_mut(len / 2);
            Some(Box::new([Self::build(left), Self::build(right)]))
        };
        Self {
            lo,
            hi,
            children,
            len,
        }
    }

    fn hit(&self, items: &[Triangle], o: DVec3, d: DVec3, nearest: &mut f64) {
        let (mut lo, mut hi) = (0.0f64, *nearest);
        for k in 0..3 {
            if d[k] == 0.0 {
                if o[k] < self.lo[k] || o[k] > self.hi[k] {
                    return;
                }
            } else {
                let a = (self.lo[k] - o[k]) / d[k];
                let b = (self.hi[k] - o[k]) / d[k];
                lo = lo.max(a.min(b));
                hi = hi.min(a.max(b));
                if lo > hi {
                    return;
                }
            }
        }
        if let Some(children) = &self.children {
            let (left, right) = items.split_at(children[0].len);
            children[0].hit(left, o, d, nearest);
            children[1].hit(right, o, d, nearest);
        } else {
            for t in items {
                let [a, b, c] = t.points;
                if let Some(hit) = hit_triangle(o, d, a, b, c) {
                    *nearest = nearest.min(hit);
                }
            }
        }
    }
}

/// Видимые и закрытые точки над выбранной поверхностью.
pub fn sample(
    terrain: &Part,
    xy: [f64; 2],
    antenna: f64,
    radius: f64,
    receiver: f64,
    levels: u32,
) -> Option<Vec<([f64; 3], bool)>> {
    let Indices::Triangles(faces) = &terrain.indices else {
        return None;
    };
    if ![xy[0], xy[1], antenna, radius, receiver]
        .into_iter()
        .all(f64::is_finite)
        || antenna <= 0.0
        || radius <= 0.0
        || receiver <= 0.0
        || !(1..=MAX_RECEIVER_LEVELS).contains(&levels)
    {
        return None;
    }
    let center = DVec3::new(xy[0], xy[1], 0.0);
    let mut items: Vec<_> = faces
        .iter()
        .filter_map(|&[a, b, c]| {
            let point = |i: u32| {
                terrain
                    .verts
                    .get(i as usize)
                    .map(|p| DVec3::from(*p) - center)
            };
            let points = [point(a)?, point(b)?, point(c)?];
            let [a, b, c] = points;
            let lo = a.min(b).min(c);
            let hi = a.max(b).max(c);
            (a.is_finite()
                && b.is_finite()
                && c.is_finite()
                && lo.x <= radius
                && lo.y <= radius
                && hi.x >= -radius
                && hi.y >= -radius)
                .then_some(Triangle { points, lo, hi })
        })
        .collect();
    if items.is_empty() {
        return None;
    }
    let tree = Node::build(&mut items);
    let hit = |o, d| {
        let mut nearest = f64::INFINITY;
        tree.hit(&items, o, d, &mut nearest);
        nearest
    };
    let top = tree.hi.z + 1.0;
    let drop = DVec3::new(0.0, 0.0, tree.lo.z - 1.0 - top);
    let ground = |x, y| {
        let o = DVec3::new(x, y, top);
        let t = hit(o, drop);
        t.is_finite().then_some(top + t * drop.z)
    };
    let source = DVec3::new(0.0, 0.0, ground(0.0, 0.0)? + antenna);
    let mut points = Vec::new();
    const GRID: i32 = 24;
    let step = radius / f64::from(GRID);
    for i in -GRID..=GRID {
        for j in -GRID..=GRID {
            if i * i + j * j > GRID * GRID || (i == 0 && j == 0) {
                continue;
            }
            let (x, y) = (step * f64::from(i), step * f64::from(j));
            if let Some(z) = ground(x, y) {
                for level in 1..=levels {
                    let level = f64::from(level) / f64::from(levels);
                    let target = DVec3::new(x, y, z + receiver * level);
                    points.push((
                        (target + center).into(),
                        !hit(source, target - source).is_finite(),
                    ));
                }
            }
        }
    }
    Some(points)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ridge_blocks_low_receivers_but_releases_high_ones() {
        let profile = [(-15., 0.), (0., 0.), (4., 8.), (8., 0.), (15., 0.)];
        let verts = profile
            .into_iter()
            .flat_map(|(x, z)| [[x, -10., z], [x, 10., z]])
            .collect();
        let faces = (0..8)
            .step_by(2)
            .flat_map(|i| [[i, i + 2, i + 3], [i, i + 3, i + 1]])
            .collect();
        let terrain = Part {
            name: String::new(),
            verts,
            indices: Indices::Triangles(faces),
            colors: None,
            sizes: None,
            texture: None,
        };
        let coverage = sample(&terrain, [0., 0.], 1., 12., 30., 3).unwrap();
        let at_end: Vec<_> = coverage
            .iter()
            .filter(|(p, _)| p[0] == 12. && p[1] == 0.)
            .map(|(_, visible)| *visible)
            .collect();
        assert_eq!(at_end, vec![false, false, true]);
        let high_only = sample(&terrain, [0., 0.], 1., 12., 30., 1).unwrap();
        assert_eq!(coverage.len(), 3 * high_only.len());
        assert!(
            high_only
                .iter()
                .any(|(p, seen)| p[0] == 12. && p[1] == 0. && *seen)
        );
        assert!(sample(&terrain, [30., 0.], 1., 12., 30., 3).is_none());
        assert!(sample(&terrain, [0., 0.], 1., 12., 30., 0).is_none());
    }
}
