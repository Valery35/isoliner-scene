// Isoliner Scene - сцена Isoliner3D без QGIS.
// Copyright (C) 2026 ООО «Информ++». Лицензия Apache 2.0.
// SPDX-License-Identifier: Apache-2.0

//! 2.27 «Тело из поверхности». Перенос tools/surface_to_body.py.

use std::collections::BTreeSet;
use tool_spec::Body;

pub struct ResultBody {
    pub body: Body,
    pub area: f64,
    pub volume: f64,
}

pub fn close(input: &Body, base: f64) -> Result<ResultBody, &'static str> {
    if input.faces.is_empty() {
        return Err("В поверхности нет треугольников.");
    }
    if input.verts.len() > u32::MAX as usize / 2
        || input.verts.iter().flatten().any(|v| !v.is_finite())
        || input
            .faces
            .iter()
            .flatten()
            .any(|&i| i as usize >= input.verts.len())
    {
        return Err("Некорректная геометрия поверхности.");
    }
    let (mut verts, mut faces) = crate::shell::weld(&input.verts, &input.faces, 1e-6);
    if !base.is_finite()
        || faces
            .iter()
            .flatten()
            .any(|&i| base >= verts[i as usize][2])
    {
        return Err("Отметка дна должна быть ниже всех вершин поверхности.");
    }
    let mut xy = BTreeSet::new();
    let bits = |v: f64| if v == 0.0 { 0 } else { v.to_bits() };
    if verts.iter().any(|p| !xy.insert((bits(p[0]), bits(p[1])))) {
        return Err("В одной точке плана несколько отметок поверхности.");
    }
    let mut edges = BTreeSet::new();
    let (mut area, mut volume) = (0.0, 0.0);
    for face in &mut faces {
        let [a, b, c] = face.map(|i| verts[i as usize]);
        let cross = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
        if cross == 0.0 || !cross.is_finite() {
            return Err("Есть треугольники без площади в плане.");
        }
        if cross < 0.0 {
            face.reverse();
        }
        let [i, j, k] = *face;
        if !edges.insert((i, j)) || !edges.insert((j, k)) || !edges.insert((k, i)) {
            return Err("Грани поверхности повторяются или перекрываются по ребру.");
        }
        let face_area = cross.abs() / 2.0;
        area += face_area;
        volume += face_area * ((a[2] - base) + (b[2] - base) + (c[2] - base)) / 3.0;
    }
    let border: Vec<_> = edges
        .iter()
        .copied()
        .filter(|&(i, j)| !edges.contains(&(j, i)))
        .collect();
    if !area.is_finite() || !volume.is_finite() {
        return Err("Некорректная геометрия поверхности.");
    }
    let mut degree = vec![0u32; verts.len()];
    for &(i, j) in &border {
        degree[i as usize] += 1;
        degree[j as usize] += 1;
    }
    if border.is_empty() || degree.iter().any(|&d| d != 0 && d != 2) {
        return Err("Рёбра поверхности не образуют замкнутые контуры.");
    }
    let n = verts.len() as u32;
    let bottom: Vec<_> = verts.iter().map(|p| [p[0], p[1], base]).collect();
    verts.extend(bottom);
    let bottom: Vec<_> = faces
        .iter()
        .map(|&[a, b, c]| [c + n, b + n, a + n])
        .collect();
    faces.extend(bottom);
    for (i, j) in border {
        faces.extend([[j, i, i + n], [j, i + n, j + n]]);
    }
    Ok(ResultBody {
        body: Body { verts, faces },
        area,
        volume,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    #[test]
    fn matches_qgis_surface_to_body() {
        let runs: Vec<Value> =
            serde_json::from_slice(include_bytes!("../../../fixtures/surface_to_body.json"))
                .unwrap();
        for run in runs {
            let input = &run["input"]["INPUT"];
            let body = Body {
                verts: serde_json::from_value(input["verts"].clone()).unwrap(),
                faces: serde_json::from_value(input["faces"].clone()).unwrap(),
            };
            let got = close(&body, run["values"]["BASE"].as_f64().unwrap());
            if let Some(message) = run["error"]["template"].as_str() {
                assert_eq!(got.err(), Some(message));
            } else {
                let got = got.unwrap();
                let want = &run["output"]["OUTPUT"]["features"][0];
                assert_eq!(got.volume, want["values"][0].as_f64().unwrap());
                assert_eq!(got.area, want["values"][1].as_f64().unwrap());
                assert_eq!(
                    got.body.verts.len() as u64,
                    want["n_verts"].as_u64().unwrap()
                );
                assert_eq!(
                    got.body.faces.len() as u64,
                    want["n_faces"].as_u64().unwrap()
                );
                assert_eq!(
                    crate::shell::defects(&got.body.verts, &got.body.faces),
                    (0, 0)
                );
            }
        }
    }
}
