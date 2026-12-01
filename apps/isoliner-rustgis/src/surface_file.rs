// Isoliner Scene - сцена Isoliner3D без QGIS.
// Copyright (C) 2026 ООО «Информ++». Лицензия Apache 2.0.
// SPDX-License-Identifier: Apache-2.0

use std::io::Read;
use std::path::Path;

use rustgis_kit::Failure;
use scene_format::{Indices, Part};
use serde_json::{Value as J, json};
use tool_spec::{Arg, Body, Lang};

use crate::i18n::tr;

pub fn run(
    values: &J,
    lang: Lang,
    path: &Path,
    show: impl FnOnce(&Path) -> Result<(), String>,
) -> Result<(J, Vec<String>), Failure> {
    let bad = |key| Failure::Values(tr(lang, key, &[]));
    let failed = |key| Failure::Run(tr(lang, key, &[]));
    let source = values["SCENE"]
        .as_str()
        .filter(|s| !s.is_empty())
        .ok_or_else(|| bad("Укажите пакет исходной поверхности."))?;
    let base = values["BASE"].as_f64().unwrap_or(0.0);
    let mut bytes = Vec::new();
    const LIMIT: u64 = 512 * 1024 * 1024;
    std::fs::File::open(source)
        .and_then(|f| f.take(LIMIT + 1).read_to_end(&mut bytes))
        .map_err(|e| Failure::Run(e.to_string()))?;
    if bytes.len() as u64 > LIMIT {
        return Err(bad("Пакет поверхности больше 512 МиБ."));
    }
    let mut pkg = scene_format::read_package(&bytes).map_err(|e| Failure::Run(e.to_string()))?;
    let crs = &pkg.meta.crs;
    if matches!(crs.authid.as_str(), "EPSG:4326" | "EPSG:4979" | "OGC:CRS84")
        || ["GEOGCRS[", "GEOGCS[", "GEODCRS["]
            .iter()
            .any(|key| crs.wkt.trim_start().starts_with(key))
    {
        return Err(bad("Нужна система координат в метрах."));
    }
    let mut surfaces = pkg.parts.into_iter().enumerate().filter(|(index, part)| {
        matches!(&part.indices, Indices::Triangles(t) if !t.is_empty())
            && !pkg
                .meta
                .parts
                .iter()
                .any(|info| info.node == *index && info.decor)
    });
    let Some((
        _,
        Part {
            verts,
            indices: Indices::Triangles(faces),
            ..
        },
    )) = surfaces.next()
    else {
        return Err(bad("В пакете нужна одна треугольная поверхность."));
    };
    if surfaces.next().is_some() {
        return Err(bad("В пакете нужна одна треугольная поверхность."));
    }
    let result = tools::surface_to_body::close(&Body { verts, faces }, base).map_err(failed)?;
    let title = tr(lang, "Тело из поверхности", &[]);
    pkg.meta.name = title.clone();
    pkg.meta.module = "isoliner-rustgis".into();
    pkg.meta.version = env!("CARGO_PKG_VERSION").into();
    pkg.meta.parts.clear();
    pkg.meta.state = json!({"scene_crs": crs.authid});
    pkg.parts = vec![Part {
        name: title.clone(),
        verts: result.body.verts,
        indices: Indices::Triangles(result.body.faces),
        colors: None,
        sizes: None,
        texture: None,
    }];
    let output = scene_format::write_package(&pkg).map_err(|e| Failure::Run(e.to_string()))?;
    rustgis_kit::window::write_replace(path, &output).map_err(Failure::Run)?;
    let mut messages = vec![
        tr(
            lang,
            "Объём тела %.3f м3, площадь в плане %.3f м2.",
            &[Arg::Float(result.volume), Arg::Float(result.area)],
        ),
        tr(
            lang,
            "Пакет результата: %s",
            &[Arg::Text(path.display().to_string())],
        ),
    ];
    if let Err(e) = show(path) {
        messages.push(tr(lang, "Окно сцены не запустилось: %s", &[Arg::Text(e)]));
    }
    Ok((
        json!({"OUTPUT": {
            "name": title, "geometry": "none",
            "fields": [{"name": "volume", "type": "double"}, {"name": "plan_area", "type": "double"},
                       {"name": "scene", "type": "string"}],
            "features": [{"values": [result.volume, result.area, path.display().to_string()]}]
        }}),
        messages,
    ))
}
