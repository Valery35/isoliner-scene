// Isoliner Scene - сцена Isoliner3D без QGIS.
// Copyright (C) 2026 ООО «Информ++». Лицензия Apache 2.0.
// SPDX-License-Identifier: Apache-2.0

//! Isoliner3D как продукт крейта `rustgis-kit`: что у расширения своё.
//!
//! Общее с другими расширениями линейки (протокол RustGIS, окно
//! инструмента по tools.json, системы координат, итоги слоями, высоты
//! итогов, упаковка) - в `rustgis-kit` (`C:\Dev\rustgis-kit`). Здесь:
//!
//! - расчёт инструментов крейтом `tools` по значениям прогона модуля
//!   ([`Isoliner::compute`]);
//! - окно сцены Isoliner Scene: сцена из слоёв проекта, пакет `.i3dscene`,
//!   итоги с высотой своим пакетом ([`Isoliner::show`]);
//! - команды `scene`, `tools`, `run`, `about` ([`crate::plugin`]).

use std::path::{Path, PathBuf};

use rustgis_kit::catalog::Tool as KitTool;
use rustgis_kit::project::{Layers, project_layers};
use rustgis_kit::{Call, Failure, Lang as KitLang, Options, Product, Store};
use serde_json::{Value as J, json};
use tool_spec::{Arg, Lang, VecReport};

use crate::plugin::{self, Context};
use crate::{convert, i18n, layers};

/// Инструменты Isoliner3D в RustGIS, в порядке панели.
pub const OPTIONS: Options = Options {
    toolbox: "Isoliner3D",
    offered: &[
        "sweep_body",
        "contour_crown",
        "surface_to_body",
        "bench_report",
        "density_3d",
        "desurvey_holes",
        "fill_to_volume",
        "hole_intervals",
        "select_by_shell",
        "zonal_shell_stats",
        "boolean_shells",
    ],
    // устья 2.17 таблицей с X и Y в метрах своей системы
    xy_tables: &[("desurvey_holes", "COLLARS")],
};

/// Поля адаптера RustGIS поверх описаний QGIS.
fn rustgis_tools(tools_json: &[u8]) -> Result<Vec<u8>, String> {
    let mut catalog: J = serde_json::from_slice(tools_json).map_err(|e| e.to_string())?;
    if let Some(params) = catalog
        .get_mut("tools")
        .and_then(J::as_array_mut)
        .and_then(|tools| tools.iter_mut().find(|tool| tool["name"] == "density_3d"))
        .and_then(|tool| tool.get_mut("params"))
        .and_then(J::as_array_mut)
        && !params.iter().any(|param| param["key"] == "Z_FIELD")
    {
        let param = json!({
            "key": "Z_FIELD", "kind": "field", "parent": "INPUT",
            "numeric": true, "optional": true,
            "label": {"ru": "Поле высоты точек (м)", "en": "Point elevation field (m)"},
            "hint": {
                "ru": "Числовая отметка для каждой точки. Если поле пустое, используется Z геометрии.",
                "en": "Numeric elevation for each point. Leave the field unset to use geometry Z."
            }
        });
        params.insert(1.min(params.len()), param);
    }
    if let Some(params) = catalog["tools"]
        .as_array_mut()
        .and_then(|tools| tools.iter_mut().find(|t| t["name"] == "bench_report"))
        .and_then(|tool| tool["params"].as_array_mut())
        && !params.iter().any(|p| p["key"] == "Z_FIELD")
    {
        let index = params
            .iter()
            .position(|p| p["key"] == "ZBOT")
            .map_or(params.len(), |i| i + 1);
        params.insert(index, json!({
            "key": "Z_FIELD", "kind": "field", "parent": "BLOCKS",
            "numeric": true, "optional": true,
            "label": {"ru": "Отметка центра блока (м)", "en": "Block centre elevation (m)"},
            "hint": {
                "ru": "Если при импорте пропала координата Z, выберите поле отметки центра. Пара полей верха и низа имеет приоритет. Пустые отметки пропускаются.",
                "en": "Choose a centre elevation field if import lost Z. A pair of top and bottom fields takes precedence. Missing elevations are skipped."
            }
        }));
    }
    serde_json::to_vec(&catalog).map_err(|e| e.to_string())
}

pub fn kit_catalog(tools_json: &[u8]) -> Result<rustgis_kit::Catalog, String> {
    let mut catalog: J =
        serde_json::from_slice(&rustgis_tools(tools_json)?).map_err(|e| e.to_string())?;
    if let Some(tool) = catalog["tools"].as_array_mut().and_then(|tools| {
        tools
            .iter_mut()
            .find(|tool| tool["name"] == "surface_to_body")
    }) {
        tool["help"] = json!({
            "ru": "Замыкает треугольную поверхность из пакета сцены вертикальными стенками и горизонтальным дном. Результат — пакет сцены и таблица с объёмом.",
            "en": "Closes a triangulated surface from a scene package with vertical walls and a flat base. Returns a scene package and a volume table."
        });
        if let Some(input) = tool["params"]
            .as_array_mut()
            .and_then(|params| params.iter_mut().find(|param| param["key"] == "INPUT"))
        {
            *input = json!({"key": "SCENE", "kind": "file", "extensions": ["i3dscene"],
             "label": {"ru": "Пакет исходной поверхности", "en": "Surface scene package"},
             "hint": {"ru": "Пакет с одной треугольной поверхностью в метрах.", "en": "A package containing one triangulated surface in metres."}});
        }
    }
    rustgis_kit::Catalog::parse(serde_json::to_vec(&catalog).map_err(|e| e.to_string())?)
}

pub fn tool_catalog(tools_json: &[u8]) -> Result<tool_spec::Catalog, String> {
    tool_spec::parse_catalog(&rustgis_tools(tools_json)?)
}

/// Своя вкладка ленты RustGIS для plugin.json. Манифест собирает тест
/// (`ISOLINER_MANIFEST=1`), поэтому вкладка есть только в тестовой сборке.
#[cfg(test)]
pub mod ribbon {
    use super::{J, json};
    use rustgis_kit::manifest::{Group, Item, Label, Layout, Tab};

    const fn l(en: &'static str, ru: &'static str) -> Label {
        Label { en, ru }
    }

    pub static TAB: Tab = Tab {
        label: l("Isoliner3D", "Isoliner3D"),
        groups: &[Group {
            label: l("Scene", "Сцена"),
            layout: Layout::Large,
            items: &[Item::Command("scene"), Item::Command("about")],
        }],
    };

    fn toolbox_group(name: &str) -> Option<(Label, Label)> {
        let bed = l("1. Bed and block model", "1. Пласт и блочная модель");
        let interpolation = l("2. 3D interpolation", "2. 3D-интерполяция");
        Some(match name {
            "bench_report" => (bed, l("Reports", "Отчёты")),
            "sweep_body" | "contour_crown" | "surface_to_body" => {
                (interpolation, l("Bodies", "Тела"))
            }
            "boolean_shells" | "select_by_shell" | "zonal_shell_stats" | "fill_to_volume" => {
                (interpolation, l("Shells", "Оболочки"))
            }
            "desurvey_holes" | "hole_intervals" => (interpolation, l("Boreholes", "Скважины")),
            "density_3d" => (interpolation, l("Density", "Плотность")),
            _ => return None,
        })
    }

    /// Команды расширения, как в `commands` plugin.json.
    pub const COMMANDS: &[&str] = &["scene", "tools", "run", "about"];

    pub fn tools_section(catalog: &rustgis_kit::Catalog) -> (Vec<J>, serde_json::Map<String, J>) {
        let (mut tools, mut ru) = rustgis_kit::manifest::tools_section(catalog, &super::OPTIONS);
        for item in &mut tools {
            if item["id"] == "desurvey-holes"
                && let Some(collars) = item["params"]
                    .as_array_mut()
                    .and_then(|params| params.iter_mut().find(|p| p["name"] == "collars"))
            {
                collars["verticalCrs"] = json!(true);
            }
            if let Some(tool) = item["id"].as_str().and_then(|id| catalog.by_rg_id(id))
                && let Some((group, subgroup)) = toolbox_group(&tool.name)
            {
                item["toolbox"] = json!(format!("Isoliner3D › {} › {}", group.en, subgroup.en));
                ru.insert(group.en.into(), json!(group.ru));
                ru.insert(subgroup.en.into(), json!(subgroup.ru));
            }
        }
        tools.sort_by(|a, b| {
            let code = |item: &J| {
                item["id"]
                    .as_str()
                    .and_then(|id| catalog.by_rg_id(id))
                    .map_or("", |tool| tool.code.as_str())
            };
            a["toolbox"]
                .as_str()
                .cmp(&b["toolbox"].as_str())
                .then_with(|| code(a).cmp(code(b)))
        });
        (tools, ru)
    }
}

/// Папка данных расширения во временной папке системы.
pub fn home() -> PathBuf {
    rustgis_kit::store::temp_home("isoliner3d")
}

/// Пакет сцены из слоёв проекта.
pub fn scene_path() -> PathBuf {
    home().join("RustGIS.i3dscene")
}

/// Файл выбора системы сцены (поле `scene_crs` окна, ключ `--crs-file`).
pub fn crs_path() -> PathBuf {
    scene_path().with_extension("crs")
}

/// Пакеты объёмных итогов инструментов.
pub fn results_dir() -> PathBuf {
    scene_path().with_extension("results")
}

/// Хранилище высот итогов.
pub fn store() -> Store {
    Store::new(scene_path().with_extension("bodies"))
}

fn lang(l: KitLang) -> Lang {
    match l {
        KitLang::Ru => Lang::Ru,
        KitLang::En => Lang::En,
    }
}

/// Записать пакет сцены из слоёв заменой: окно не прочтёт его наполовину.
pub fn write_scene(layers: &Layers, path: &Path, title: &str) -> Result<usize, String> {
    // RustGIS 0.13 возвращает локальные метры даже без запроса исходной СК.
    let local = layers
        .list
        .iter()
        .filter(|(_, fc)| {
            fc.pointer("/crs/properties/name")
                .and_then(J::as_str)
                .is_some_and(|s| s.eq_ignore_ascii_case("ENGINEERING"))
        })
        .count();
    let crs = if local > 0 {
        if local != layers.list.len()
            || layers
                .crs
                .as_deref()
                .is_some_and(|c| !c.eq_ignore_ascii_case("ENGINEERING"))
        {
            return Err("Cannot combine ENGINEERING and georeferenced layers in one scene".into());
        }
        Some("ENGINEERING")
    } else {
        layers.crs.as_deref()
    };
    let pkg = match crs {
        Some(c) => layers::package_native(&layers.list, title, c),
        None => layers::package(&layers.list, title),
    }
    .ok_or_else(|| "no features in visible layers".to_string())?;
    let bytes = scene_format::write_package(&pkg).map_err(|e| e.to_string())?;
    rustgis_kit::window::write_replace(path, &bytes)?;
    Ok(pkg.parts.len())
}

/// Isoliner3D для RustGIS.
pub struct Isoliner<'a> {
    pub ctx: Context<'a>,
    /// Описания инструментов для крейта (те же tools.json).
    pub kit: rustgis_kit::Catalog,
    /// Открыто ли окно с пакетом: замок окна. Тесту - своя проверка.
    pub window_open: fn(&Path) -> bool,
}

impl<'a> Isoliner<'a> {
    pub fn new(ctx: Context<'a>, tools_json: &[u8]) -> Result<Self, String> {
        Ok(Self {
            ctx,
            kit: kit_catalog(tools_json)?,
            window_open: rustgis_kit::window::window_open_for,
        })
    }

    /// Сцена из слоёв проекта: пакет и окно. Окно открыто - только пакет,
    /// окно перечитает его само.
    fn scene_from_layers(&self, host: &mut dyn Call, req: &J) -> J {
        let path = scene_path();
        let layers = match project_layers(
            host,
            &store(),
            &crs_path(),
            &scene_path().with_extension("export"),
        ) {
            Ok(l) => l,
            Err(e) => return json!({"error": e}),
        };
        let n = match write_scene(&layers, &path, "RustGIS") {
            Ok(n) => n,
            Err(e) => return json!({"error": e}),
        };
        if (self.window_open)(&path) {
            return json!({"ok": {"name": "RustGIS", "parts": n, "path": path.display().to_string()}});
        }
        let mut req = req.clone();
        req["params"] = json!({"path": path.display().to_string()});
        plugin::answer(&req.to_string(), &self.ctx)
    }
}

impl Product for Isoliner<'_> {
    fn catalog(&self) -> &rustgis_kit::Catalog {
        &self.kit
    }

    fn options(&self) -> &Options {
        &OPTIONS
    }

    fn store(&self) -> Store {
        store()
    }

    /// Расчёт крейтом `tools` по значениям прогона модуля.
    fn compute(&self, t: &KitTool, values: &J, l: KitLang) -> Result<(J, Vec<String>), Failure> {
        let lang = lang(l);
        if t.name == "surface_to_body" {
            return crate::surface_file::run(
                values,
                lang,
                &results_dir().join("surface_to_body.i3dscene"),
                |path| {
                    if (self.window_open)(path) {
                        Ok(())
                    } else {
                        (self.ctx.launch)(path)
                    }
                },
            );
        }
        let (Some(tool), Some(run)) = (self.ctx.catalog.tool(&t.name), tools::run_fn(&t.name))
        else {
            return Err(Failure::Run(t.name.clone()));
        };
        let args = convert::values(tool, values).map_err(|key| {
            let label = tool
                .param(&key)
                .map_or(key.clone(), |p| p.label.get(lang).to_string());
            Failure::Values(i18n::tr(
                lang,
                "%s: значение не того вида",
                &[Arg::Text(label)],
            ))
        })?;
        let wrong = tool.check(&args, lang);
        if !wrong.is_empty() {
            return Err(Failure::Values(wrong.join(", ")));
        }
        let mut report = VecReport::default();
        let result = run(&args, &mut report);
        let messages: Vec<String> = report
            .lines
            .iter()
            .map(|(_, m)| i18n::report_text(tool, m, lang))
            .collect();
        match result {
            Ok(out) => Ok((convert::outputs(tool, &out, lang), messages)),
            Err(e) => Err(Failure::Run(i18n::report_text(tool, &e.0, lang))),
        }
    }

    fn command(&self, host: &mut dyn Call, req: &J, _lang: KitLang) -> J {
        let params = rustgis_kit::host::params_of(req);
        if req["id"] == "scene" && params["path"].as_str().is_none_or(str::is_empty) {
            return self.scene_from_layers(host, req);
        }
        plugin::answer(&req.to_string(), &self.ctx)
    }

    /// Итоги с высотой - своим пакетом сцены, окно открыто - перечитает.
    fn show(&self, tool: &KitTool, solids: &[(String, J)], l: KitLang) -> Option<String> {
        let lang = lang(l);
        let title = tool.display_name(l);
        let path = results_dir().join(format!("{}.i3dscene", tool.name));
        let set = Layers {
            list: solids.to_vec(),
            crs: None,
        };
        let shown = write_scene(&set, &path, &title).and_then(|_| {
            if (self.window_open)(&path) {
                Ok(())
            } else {
                (self.ctx.launch)(&path)
            }
        });
        Some(match shown {
            Ok(()) => i18n::tr(
                lang,
                "%s: объёмный итог - в окне сцены.",
                &[Arg::Text(title)],
            ),
            Err(e) => i18n::tr(lang, "Окно сцены не запустилось: %s", &[Arg::Text(e)]),
        })
    }

    /// Слои изменились: открытое окно сцены из слоёв получает новый пакет.
    fn event(&self, host: &mut dyn Call, name: &str) {
        let path = scene_path();
        if name == "layers"
            && (self.window_open)(&path)
            && let Ok(l) =
                project_layers(host, &store(), &crs_path(), &path.with_extension("export"))
        {
            let _ = write_scene(&l, &path, "RustGIS");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    /// Тесты сцены пишут один пакет во временной папке: по очереди.
    static SCENE: std::sync::Mutex<()> = std::sync::Mutex::new(());

    #[test]
    fn engineering_keeps_metres_and_rejects_mixed_frames() {
        let path =
            std::env::temp_dir().join(format!("engineering-{}.i3dscene", std::process::id()));
        for xy in [[20.0, 30.0], [100.0, 50.0]] {
            let fc = json!({"type":"FeatureCollection",
                "crs":{"type":"name","properties":{"name":"ENGINEERING"}},
                "features":[{"type":"Feature","geometry":{"type":"Point","coordinates":xy}}]});
            let mut input = Layers {
                list: vec![("local".into(), fc)],
                crs: None,
            };
            write_scene(&input, &path, "local").unwrap();
            let bytes = std::fs::read(&path).unwrap();
            let scene = scene_format::read_package(&bytes).unwrap();
            assert_eq!(scene.meta.crs.authid, "ENGINEERING");
            assert_eq!(scene.parts[0].verts[0], [xy[0], xy[1], 0.0]);
            input.list.push(("world".into(), json!({"features":[]})));
            assert!(
                write_scene(&input, &path, "mixed")
                    .unwrap_err()
                    .contains("ENGINEERING")
            );
            assert_eq!(std::fs::read(&path).unwrap(), bytes);
        }
        std::fs::remove_file(path).unwrap();
    }

    fn catalog() -> tool_spec::Catalog {
        tool_catalog(crate::TOOLS_JSON).unwrap()
    }

    /// Строки вывода расширения.
    fn said(out: Vec<u8>) -> Vec<J> {
        String::from_utf8(out)
            .unwrap()
            .lines()
            .map(|l| serde_json::from_str(l).unwrap())
            .collect()
    }

    /// RustGIS без сессий: команда scene одним запуском, ответы host.*
    /// без id. Сцена строится из слоёв, окно запускается.
    #[test]
    fn scene_in_one_run() {
        let _turn = SCENE
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let fc = json!({"type": "FeatureCollection", "features": [
            {"type": "Feature", "geometry": {"type": "LineString", "coordinates": [[56.0, 54.7], [56.001, 54.7]]}}
        ]});
        let lines = [
            json!({"abi": 1, "kind": "command", "id": "scene", "params": {}, "lang": "ru"}),
            json!({"ok": [{"id": 1, "name": "axes", "visible": true, "raster": false}]}),
            json!({"ok": fc}),
            json!({"ok": {"projection": "mercator"}}),
        ];
        let input: String = lines.iter().map(|l| format!("{l}\n")).collect();
        let launched = Cell::new(0);
        let launch = |_: &Path| {
            launched.set(launched.get() + 1);
            Ok(())
        };
        let cat = catalog();
        let mut p = Isoliner::new(
            Context {
                catalog: &cat,
                launch: &launch,
            },
            crate::TOOLS_JSON,
        )
        .unwrap();
        p.window_open = |_| false;
        let mut out = Vec::new();
        rustgis_kit::serve(&p, input.as_bytes(), &mut out).unwrap();
        let s = said(out);
        assert_eq!(s[0]["call"]["op"], "host.layers");
        assert_eq!(s[1]["call"]["op"], "host.features");
        assert_eq!(s[2]["call"]["op"], "host.view");
        assert_eq!(s[3]["ok"]["parts"], 1, "{}", s[3]);
        assert_eq!(launched.get(), 1);
        // окно открыто - только пакет, окно перечитает его само
        p.window_open = |_| true;
        let mut out = Vec::new();
        rustgis_kit::serve(&p, input.as_bytes(), &mut out).unwrap();
        assert_eq!(said(out)[3]["ok"]["parts"], 1);
        assert_eq!(launched.get(), 1);
        // команда без слоёв - как прежде, без запросов к RustGIS
        let mut out = Vec::new();
        let line = format!("{}\n", json!({"id": "about", "lang": "en"}));
        rustgis_kit::serve(&p, line.as_bytes(), &mut out).unwrap();
        let s = said(out);
        assert_eq!(s.len(), 1);
        assert!(s[0]["ok"].is_object());
        // запрос не JSON - ответ-ошибка
        let mut out = Vec::new();
        rustgis_kit::serve(&p, &b"not json\n"[..], &mut out).unwrap();
        assert!(said(out)[0]["error"].is_string());
    }

    /// Сессия как у RustGIS: команда about по id, сцена из слоёв -
    /// расширение спрашивает host.layers и host.features, пишет пакет
    /// и отвечает тем же id.
    #[test]
    fn session_round_trip() {
        let _turn = SCENE
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let fc = json!({"type": "FeatureCollection", "features": [
            {"type": "Feature", "geometry": {"type": "LineString", "coordinates": [[57.0, 56.0, -10.0], [57.01, 56.01, -20.0]]}}
        ]});
        let layers = json!([{"id": 3, "name": "Линии", "visible": true, "raster": false},
                            {"id": 4, "name": "Растр", "visible": true, "raster": true}]);
        let lines = [
            json!({"session": {"abi": 1, "plugin": "isoliner3d", "rustgis": "0.6.0", "lang": "ru"}}),
            json!({"command": {"abi": 1, "kind": "command", "id": "about", "params": {}}, "id": 1}),
            json!({"command": {"abi": 1, "kind": "command", "id": "scene", "params": {}}, "id": 2}),
            json!({"ok": layers, "id": "kit1"}),
            json!({"ok": fc, "id": "kit2"}),
            json!({"error": "no view", "id": "kit3"}),
        ];
        let input: String = lines.iter().map(|l| format!("{l}\n")).collect();
        let launched = Cell::new(0);
        let launch = |_: &Path| {
            launched.set(launched.get() + 1);
            Ok(())
        };
        let cat = catalog();
        let mut p = Isoliner::new(
            Context {
                catalog: &cat,
                launch: &launch,
            },
            crate::TOOLS_JSON,
        )
        .unwrap();
        p.window_open = |_| false;
        let mut out = Vec::new();
        rustgis_kit::serve(&p, input.as_bytes(), &mut out).unwrap();
        let s = said(out);
        assert_eq!(s[0]["id"], 1);
        assert_eq!(s[0]["ok"]["title"], "Isoliner Scene");
        assert_eq!(s[1]["call"]["op"], "host.layers");
        assert_eq!(s[2]["call"]["op"], "host.features");
        assert_eq!(s[2]["call"]["params"]["layer"], 3);
        // проекция карты не ответила - сцена по градусам в зоне UTM
        assert_eq!(s[3]["call"]["op"], "host.view");
        assert_eq!(s[4]["id"], 2);
        assert_eq!(s[4]["ok"]["parts"], 1, "{}", s[4]);
        assert_eq!(launched.get(), 1);
        let pkg = scene_format::read_package(&std::fs::read(scene_path()).unwrap()).unwrap();
        assert_eq!(pkg.parts[0].name, "Линии");
    }
}
