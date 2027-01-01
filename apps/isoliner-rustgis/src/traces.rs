// SPDX-License-Identifier: Apache-2.0
//! Preserve survey trace ordinates across the SDK's 2D map boundary.
use rustgis_kit::{
    Call, Lang, Product,
    host::{Host, hello, parse_request},
    tool::{finish, prepare},
};
use serde_json::{Value as J, json};
use std::io::{BufRead, Write};

fn invalid() -> J {
    json!({"error":"2.17: missing collar elevation. Supply a numeric elevation field or Point Z for every collar."})
}

// RustGIS gp.run sends degrees without a CRS. A host.features request in
// layer coordinates can instead carry a named WGS84 UTM zone in metres.
fn native_utm(fc: &J) -> Result<Option<rustgis_kit::geo::Utm>, J> {
    let Some(name) = fc["crs"]["properties"]["name"].as_str() else {
        return Ok(None);
    };
    if name == "EPSG:4326" || name == "OGC:CRS84" {
        return Ok(None);
    }
    let code = name
        .strip_prefix("EPSG:")
        .and_then(|s| s.parse::<u32>().ok());
    match code {
        Some(n @ (32601..=32660 | 32701..=32760)) => Ok(Some(rustgis_kit::geo::Utm {
            zone: (n % 100) as u8,
            north: n < 32700,
        })),
        _ => Err(
            json!({"error":format!("Unsupported layer CRS {name}. Supply WGS84 degrees or WGS84 UTM.")}),
        ),
    }
}

fn trace(p: &dyn Product, req: &J, lang: Lang) -> Result<J, J> {
    let store = p.store();
    let mut job = prepare(p.catalog(), p.options(), &store, req, lang)?;
    let fc = &req["layers"][req["params"]["collars"].as_str().unwrap_or_default()];
    if fc["crs"]["properties"]["name"] == "ENGINEERING" {
        return Err(json!({"error":"2.17: local engineering coordinates require a local frame."}));
    }
    if job.values["@COLLARS"]["geometry"] != "none"
        && let Some(zone) = native_utm(fc)?
    {
        job.utm = zone;
        job.frame = rustgis_kit::geom::Frame::Native(format!("EPSG:{}", zone.epsg()));
        let rows = job.values["COLLARS"].as_array_mut().ok_or_else(invalid)?;
        let features = fc["features"].as_array().ok_or_else(invalid)?;
        if rows.len() != features.len() {
            return Err(invalid());
        }
        for (row, feature) in rows.iter_mut().zip(features) {
            let coords = &feature["geometry"]["coordinates"];
            if feature["geometry"]["type"] != "Point" || !row["xyz"].is_array() {
                return Err(json!({"error":"2.17: expected a collar point in UTM."}));
            }
            for axis in 0..2 {
                row["xyz"][axis] = json!(coords[axis].as_f64().ok_or_else(invalid)?);
            }
        }
    }
    let mut field = job.values["ZFIELD"].as_str().unwrap_or_default().to_owned();
    let meta = &job.values["@COLLARS"];
    if field.is_empty() && meta["hasz"] != true {
        let names: Vec<String> = meta["fields"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|v| v.as_str().map(str::to_owned))
            .collect();
        field = tools::colnames::guess(&names, "collar_z", &[]).ok_or_else(invalid)?;
        job.values["ZFIELD"] = json!(field);
    }
    let geom = field.is_empty();
    let vc = if geom && !fc["verticalCrs"].is_null() {
        fc["verticalCrs"].clone()
    } else {
        json!("unknown")
    };
    // Calculations and scene coordinates use metres, positive up.
    let scale =
        vc["unitToMetre"].as_f64().unwrap_or(1.) * if vc["direction"] == "down" { -1. } else { 1. };
    for row in job.values["COLLARS"].as_array_mut().ok_or_else(invalid)? {
        if geom {
            let z = row["xyz"][2].as_f64().ok_or_else(invalid)?;
            row["xyz"][2] = json!(z * scale);
        } else if tool_spec::attr_number(row["attrs"].get(&field)).is_none() {
            return Err(invalid());
        }
    }
    let (outputs, messages) = p
        .compute(job.tool, &job.values, lang)
        .map_err(|e| match e {
            rustgis_kit::Failure::Run(s) | rustgis_kit::Failure::Values(s) => json!({"error":s}),
        })?;
    let mut done = finish(&job, &outputs, messages, &store, lang);
    let raw = outputs["OUTPUT"]["features"]
        .as_array()
        .ok_or_else(invalid)?;
    if !raw.is_empty() {
        let layer = &mut done.reply["ok"]["layers"][0]["geojson"];
        let rows = layer["features"].as_array_mut().ok_or_else(invalid)?;
        if rows.len() != raw.len() {
            return Err(invalid());
        }
        for (row, original) in rows.iter_mut().zip(raw) {
            let coords = row["geometry"]["coordinates"]
                .as_array_mut()
                .ok_or_else(invalid)?;
            let points = original["geometry"]["points"]
                .as_array()
                .ok_or_else(invalid)?;
            if coords.len() != points.len() {
                return Err(invalid());
            }
            for (pos, pt) in coords.iter_mut().zip(points) {
                let v = pos.as_array_mut().ok_or_else(invalid)?;
                v.truncate(2);
                v.push(json!(pt[2].as_f64().ok_or_else(invalid)? / scale));
            }
        }
        layer["verticalCrs"] = vc;
    }
    if !done.solids.is_empty()
        && let Some(m) = p.show(job.tool, &done.solids, lang)
        && let Some(list) = done.reply["ok"]["messages"].as_array_mut()
    {
        list.push(json!(m));
    }
    Ok(done.reply)
}

pub fn tool(p: &dyn Product, req: &J, lang: Lang) -> J {
    if req["id"] == "desurvey-holes" {
        return trace(p, req, lang).unwrap_or_else(|reply| reply);
    }
    rustgis_kit::runner::run_tool(p, req, lang)
}
fn answer(p: &dyn Product, host: &mut dyn Call, req: &J, lang: Lang) -> J {
    if req["kind"] == "tool" {
        tool(p, req, lang)
    } else {
        p.command(host, req, lang)
    }
}
pub fn stdio(p: &dyn Product) -> std::process::ExitCode {
    match serve(p, std::io::stdin().lock(), std::io::stdout().lock()) {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            std::process::ExitCode::FAILURE
        }
    }
}

pub fn serve(p: &dyn Product, mut input: impl BufRead, output: impl Write) -> Result<(), String> {
    let mut first = String::new();
    if input.read_line(&mut first).map_err(|e| e.to_string())? == 0 {
        return Err("RustGIS: no request".into());
    }
    let mut host = Host::new(input, output);
    if let Some(default_lang) = hello(&first) {
        while let Some(message) = host.next_message() {
            if let Some(request) = message.get("command") {
                let mut request = request.clone();
                if request.get("lang").is_none() {
                    request["lang"] = json!(default_lang);
                }
                let mut reply = answer(p, &mut host, &request, Lang::of(request["lang"].as_str()));
                reply["id"] = message["id"].clone();
                host.send(&reply)?;
            } else if let Some(event) = message["event"].as_str() {
                p.event(&mut host, event);
            }
        }
        Ok(())
    } else {
        let reply = match parse_request(&first) {
            Ok(request) => answer(p, &mut host, &request, Lang::of(request["lang"].as_str())),
            Err(e) => json!({"error": e}),
        };
        host.send(&reply)
    }
}
