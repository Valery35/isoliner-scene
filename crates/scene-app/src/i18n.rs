// Isoliner Scene - сцена Isoliner3D без QGIS.
// Copyright (C) 2026 ООО «Информ++». Лицензия Apache 2.0.
// SPDX-License-Identifier: Apache-2.0

//! Тексты окна на двух языках. Ключ - русский текст.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    Ru,
    En,
}

impl Lang {
    /// Язык системы: русский для ru, иначе английский.
    pub fn system() -> Self {
        #[cfg(not(target_arch = "wasm32"))]
        let locale = sys_locale::get_locale();
        // в браузере - язык браузера
        #[cfg(target_arch = "wasm32")]
        let locale = web_sys::window().and_then(|w| w.navigator().language());
        match locale {
            Some(l) if l.to_lowercase().starts_with("ru") => Lang::Ru,
            Some(_) => Lang::En,
            None => Lang::Ru,
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            Lang::Ru => "ru",
            Lang::En => "en",
        }
    }

    pub fn from_code(s: &str) -> Self {
        if s == "en" { Lang::En } else { Lang::Ru }
    }
}

const TABLE: &[(&str, &str)] = &[
    ("Открыть", "Open"),
    ("Сохранить как", "Save as"),
    ("Пакет сцены Isoliner3D", "Isoliner3D scene package"),
    ("Вписать", "Fit"),
    ("Камера пакета", "Package camera"),
    ("Параллельная проекция", "Orthographic projection"),
    ("Преувеличение", "Exaggeration"),
    ("Непрозрачность", "Opacity"),
    ("Части", "Parts"),
    ("Виды", "Views"),
    ("Добавить вид", "Add view"),
    ("Убрать вид", "Remove view"),
    ("Облёт по видам", "Fly through views"),
    ("Оборот", "Orbit"),
    ("Стоп", "Stop"),
    ("Вид %d", "View %d"),
    ("Сцена", "Scene"),
    ("Система координат", "Coordinate system"),
    ("без системы", "none"),
    ("Точка начала", "Origin"),
    ("Записал", "Written by"),
    ("тело", "body"),
    ("линии", "lines"),
    ("оформление", "decor"),
    ("объём %s м3", "volume %s m3"),
    ("не замкнуто", "not closed"),
    ("точки: %s", "points: %s"),
    ("значки", "marks"),
    (
        "Перетащите пакет .i3dscene в окно или нажмите «Открыть».",
        "Drop an .i3dscene package into the window or press Open.",
    ),
    ("Не открылось: %s", "Could not open: %s"),
    ("Не записалось: %s", "Could not save: %s"),
    ("Записано: %s", "Saved: %s"),
    (
        "Левая кнопка - вращение, Ctrl + левая или средняя - сдвиг, колесо - масштаб, Ctrl + колесо - угол обзора, щелчок правой - центр вращения, щелчок левой - опрос точки.",
        "Left button rotates, Ctrl + left or middle pans, the wheel zooms, Ctrl + wheel changes the field of view, a right click sets the rotation center, a left click probes a point.",
    ),
    ("Градиентный фон", "Gradient background"),
    ("Поделиться", "Share"),
    ("Снимок PNG", "PNG snapshot"),
    ("Кадры PNG", "PNG frames"),
    ("Кадры PNG…", "PNG frames…"),
    ("Оборот вокруг сцены", "Orbit around the scene"),
    ("Переход между видами", "Transition between views"),
    ("Пауза на виде", "Pause at a view"),
    ("Угол оборота", "Orbit angle"),
    ("Длительность оборота", "Orbit duration"),
    (
        "Кадры 25 в секунду, размер окна сцены, имена frame_00000.png и дальше. Склеивают их программой монтажа или ffmpeg.",
        "25 frames per second at the scene window size, named frame_00000.png and on. Join them in a video editor or with ffmpeg.",
    ),
    ("Выбрать папку и записать", "Choose a folder and record"),
    ("Куда складывать кадры", "Folder for the frames"),
    ("Прервать", "Stop recording"),
    ("Запись кадров: %s из %s", "Recording frames: %s of %s"),
    (
        "Запись прервана: %s. Записано кадров: %s.",
        "Recording stopped: %s. Frames written: %s.",
    ),
    (
        "Запись прервана на кадре %s из %s.",
        "Recording stopped at frame %s of %s.",
    ),
    (
        "Записано кадров: %s, %s с ролика: %s",
        "Frames written: %s, %s s of video: %s",
    ),
    (
        "Склеить в MP4 (ffmpeg из PATH)",
        "Join into MP4 (ffmpeg from PATH)",
    ),
    ("Склейка MP4 из %s кадров…", "Joining %s frames into MP4…"),
    (
        "Записано кадров: %s, ролик MP4: %s",
        "Frames written: %s, MP4 video: %s",
    ),
    (
        "ffmpeg не найден в PATH. Кадры PNG остались в папке %s",
        "ffmpeg was not found in PATH. The PNG frames are kept in %s",
    ),
    (
        "ffmpeg не склеил ролик: %s. Кадры PNG остались в папке %s",
        "ffmpeg could not make the video: %s. The PNG frames are kept in %s",
    ),
    ("поток склейки оборвался", "the joining thread broke off"),
    ("Перечитать пакет с диска", "Reload the package from disk"),
    ("Вид сверху, план", "Top view, plan"),
    (
        "Сбросить вид: угол обзора, ракурс и кадр по сцене",
        "Reset the view: field of view, angle and framing to the scene",
    ),
    (
        "Вид по разрезу: камера поперёк линии обрезки, поворот заперт, остаются сдвиг и масштаб",
        "Section view: the camera looks across the clip line, rotation is locked, pan and zoom remain",
    ),
    (
        "Координатный короб: деления и подписи по осям",
        "Coordinate box: ticks and labels on the axes",
    ),
    (
        "Рисовать контур по поверхности: щелчок ставит вершину",
        "Draw a contour on the surface: a click places a vertex",
    ),
    ("Снять последнюю вершину", "Remove the last vertex"),
    (
        "Замкнуть контур и обрезать сцену",
        "Close the contour and clip the scene",
    ),
    (
        "Завершить линию и резать по ней",
        "Finish the line and cut along it",
    ),
    (
        "Показывать разметку: контур и линию разреза",
        "Show the markup: contour and section line",
    ),
    (
        "Снять обрезку, наброски и точку опроса",
        "Remove the clip, the sketches and the probe point",
    ),
    (
        "Сохранить пакет сцены (.i3dscene)",
        "Save the scene package (.i3dscene)",
    ),
    (
        "Вращать сцену (ещё раз - остановить)",
        "Spin the scene (again to stop)",
    ),
    (
        "Виды облёта: запомнить текущий вид, убрать, перейти к виду",
        "Fly-through views: remember the current view, remove, go to a view",
    ),
    (
        "Записать видео: оборот вокруг сцены или облёт по видам, файлом MP4 или кадрами PNG",
        "Record a video: orbit around the scene or a fly-through, as an MP4 file or PNG frames",
    ),
    (
        "Положить кадр сцены в буфер обмена (Ctrl+C)",
        "Copy the scene frame to the clipboard (Ctrl+C)",
    ),
    (
        "Сохранить кадр сцены в файл PNG",
        "Save the scene frame to a PNG file",
    ),
    (
        "Вертикальное преувеличение. Единица - натуральный масштаб.",
        "Vertical exaggeration. One is true scale.",
    ),
    // система координат сцены (окно из RustGIS)
    (
        "Система координат задаётся кодом EPSG, например EPSG:32640.",
        "The coordinate system is an EPSG code, for example EPSG:32640.",
    ),
    (
        "Система применится при следующем нажатии «Сцена» в RustGIS.",
        "The system applies the next time you press Scene in RustGIS.",
    ),
    // левая колонка
    ("Открыть…", "Open…"),
    ("Сохранить", "Save"),
    ("Язык окна", "Window language"),
    ("Все", "All"),
    ("Ничего", "None"),
    ("%s м3", "%s m3"),
    ("поверхность", "surface"),
    ("Прервать запись", "Stop recording"),
    ("Остановить облёт", "Stop the flight"),
    ("Сведения о сцене", "About the scene"),
    ("Пакет сцены (.i3dscene)…", "Scene package (.i3dscene)…"),
    ("Ссылка на сцену…", "Link to the scene…"),
    // выгрузка сцены
    (
        "GLB - сцена с цветом, линиями и привязкой",
        "GLB - the scene with colour, lines and georeference",
    ),
    (
        "STL - оболочки для CAD одним телом",
        "STL - shells for CAD as one body",
    ),
    (
        "OBJ - оболочки для CAD, часть - группа",
        "OBJ - shells for CAD, a group per part",
    ),
    (
        "Выгружать нечего: на экране нет тел из треугольников.",
        "Nothing to export: no triangle bodies are shown.",
    ),
    // окно «Параметры сцены»: подписи полей - из списка модуля
    // fixtures/scene_params.json, здесь только подсказка кнопки
    (
        "Параметры сцены: вид, камера, оформление, короб, обрезка",
        "Scene settings: view, camera, look, box, clipping",
    ),
    ("Запомнить текущий вид", "Remember the current view"),
    (
        "Кадр %s x %s в буфере обмена.",
        "Frame %s x %s copied to the clipboard.",
    ),
    (
        "Пакет обновился, камера на месте: %s",
        "The package was updated, the camera stays: %s",
    ),
    ("Измерение", "Measure"),
    (
        "Щелчок - точка, двойной щелчок - замкнуть контур, правая кнопка или Backspace - убрать точку, Esc - начать заново.",
        "Click adds a point, double click closes the contour, right button or Backspace removes a point, Esc starts over.",
    ),
    (
        "Мимо объекта: точка не поставлена.",
        "Missed the objects: no point added.",
    ),
    ("Точек", "Points"),
    ("Точек: %s", "Points: %s"),
    ("Длина по наклону", "Slope length"),
    ("Проложение", "Plan length"),
    ("Превышение", "Rise"),
    ("Уклон", "Gradient"),
    ("Площадь в плане", "Plan area"),
    ("Периметр в плане", "Plan perimeter"),
    ("Периметр по наклону", "Slope perimeter"),
    (
        "Площадь в плане %s м2, периметр %s м",
        "Plan area %s m2, perimeter %s m",
    ),
    (
        "Длина %s м, проложение %s м, превышение %s м",
        "Length %s m, plan length %s m, rise %s m",
    ),
    ("Снимок %s x %s: %s", "Snapshot %s x %s: %s"),
    ("Копировать", "Copy"),
    (
        "Пакет открыт с диска: по ссылке откроется сцена демо с этой камерой. Пакет по ссылке - адрес файла в параметре ?scene=.",
        "The package was opened from disk: the link opens the demo scene with this camera. To share a package, put its address into the ?scene= parameter.",
    ),
    ("Загружается: %s", "Loading: %s"),
    ("Не загрузилось: %s", "Could not load: %s"),
    ("Вид сверху", "Top view"),
    ("Сбросить вид", "Reset view"),
    ("Вращение", "Spin"),
    (
        "%s: X %s, Y %s, отметка %s м",
        "%s: X %s, Y %s, elevation %s m",
    ),
    (
        "Центр вращения: %s, %s, отметка %s м.",
        "Rotation center: %s, %s, elevation %s m.",
    ),
    (
        "Центр вращения - вся сцена.",
        "Rotation center: the whole scene.",
    ),
    (
        "Мимо объекта: центр не изменён. Щелчок за пределами площадки вернёт центр на всю сцену.",
        "Missed the objects: the center is unchanged. A click outside the site returns the center to the whole scene.",
    ),
    (
        "Азимут %.0f°, наклон %.0f°, удаление %s м",
        "Azimuth %.0f°, elevation %.0f°, distance %s m",
    ),
    (
        "Видеокарта недоступна: окно не может рисовать сцену.",
        "No graphics adapter: the window cannot draw the scene.",
    ),
    ("Обрезка", "Clip"),
    (
        "Контур и линия берутся из измерения: щелчками поставьте точки, двойной щелчок замыкает контур.",
        "The outline and the line come from the measurement: click to place points, double-click closes the outline.",
    ),
    ("Что оставить", "Keep"),
    ("(нет)", "(none)"),
    ("Оставить внутри", "Keep inside"),
    ("Убрать внутри", "Remove inside"),
    ("Слева от линии", "Left of the line"),
    ("Справа от линии", "Right of the line"),
    ("Коридор вдоль линии", "Corridor along the line"),
    ("Полуширина коридора, м", "Corridor half-width, m"),
    ("Закрывать торцы коридора", "Cap corridor cuts"),
    ("Поверх модели в разрезе", "Draw in front in section view"),
    ("Прямая радиовидимость", "Radio line of sight"),
    ("Число уровней приёмников", "Number of receiver levels"),
    (
        "Щёлкните по рельефу, чтобы поставить передатчик.",
        "Click the terrain to place the transmitter.",
    ),
    (
        "Высота передатчика над рельефом, м",
        "Transmitter height above terrain, m",
    ),
    ("Радиус расчёта, м", "Analysis radius, m"),
    ("Верхняя высота приёмников, м", "Maximum receiver height, m"),
    ("Рассчитать", "Calculate"),
    ("Убрать точки", "Clear points"),
    (
        "Зелёные точки видны, красные закрыты рельефом.",
        "Green points are visible. Red points are blocked by the terrain.",
    ),
    (
        "В заданном радиусе нет точек над поверхностью.",
        "No receiver points above the terrain within the selected radius.",
    ),
    (
        "Видимых точек: %s, закрытых рельефом: %s.",
        "Visible points: %s. Blocked by terrain: %s.",
    ),
    ("Отметка не ниже, м", "Elevation from, m"),
    ("Отметка не выше, м", "Elevation up to, m"),
    ("Обрезать", "Clip"),
    ("Снять обрезку", "Remove clipping"),
    (
        "Обрезка: осталось %s граней из %s.",
        "Clipping: %s of %s faces left.",
    ),
    (
        "Обрезка снята, сцена показана целиком.",
        "Clipping removed, the whole scene is shown.",
    ),
    (
        "Нужен замкнутый контур: поставьте точки измерением и замкните двойным щелчком.",
        "A closed outline is needed: place points with the measurement and close it with a double-click.",
    ),
    (
        "Нужна линия: поставьте измерением две точки и больше.",
        "A line is needed: place two or more points with the measurement.",
    ),
    (
        "Полуширина коридора должна быть больше нуля.",
        "The corridor half-width must be above zero.",
    ),
    (
        "Нечего обрезать: выберите, что оставить, или отметки.",
        "Nothing to clip: choose what to keep or the elevations.",
    ),
    ("Вид по разрезу", "Section view"),
    // стрелка севера у короба
    ("С", "N"),
    (
        "Вид по разрезу смотрит поперёк линии: поставьте измерением две точки и больше.",
        "The section view looks across a line: place two or more points with the measurement.",
    ),
    (
        "Вид по разрезу: длина линии %s м. Поворот заперт, левая кнопка сдвигает, колёсико приближает. Отжать кнопку или «Сбросить вид» - поворот снова свободен.",
        "Section view: line length %s m. Rotation is locked, the left button pans, the wheel zooms. Release the button or press «Reset view» to rotate again.",
    ),
];

/// Значок кнопки «Убрать вид» - знак умножения U+00D7. Знаков U+2715,
/// U+2716 и U+1F5D9 в шрифтах egui сборки нет, на их месте рисуется
/// пустой квадрат.
pub const ICON_REMOVE: &str = "×";

/// Перевод строки окна.
pub fn tr(lang: Lang, ru: &'static str) -> &'static str {
    match lang {
        Lang::Ru => ru,
        Lang::En => TABLE.iter().find(|(r, _)| *r == ru).map_or(ru, |(_, e)| e),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Значки и знаки окна без перевода. Новый значок вписывается сюда.
    /// Промилле - уклон в измерении.
    const ICONS: &[&str] = &[ICON_REMOVE, "‰", "°"];

    #[test]
    fn every_key_is_unique_and_translated() {
        for (i, (ru, en)) in TABLE.iter().enumerate() {
            assert!(!en.is_empty());
            assert!(TABLE.iter().skip(i + 1).all(|(r, _)| r != ru), "{ru}");
        }
        assert_eq!(tr(Lang::En, "Открыть"), "Open");
        assert_eq!(tr(Lang::En, "нет в таблице"), "нет в таблице");
    }

    /// Каждый знак текстов и значков окна есть в шрифтах egui.
    /// Знак без глифа рисуется пустым квадратом.
    #[test]
    fn every_char_has_a_glyph() {
        use eframe::egui::epaint::text::{Fonts, TextOptions};
        use eframe::egui::{FontDefinitions, FontId};
        let mut fonts = Fonts::new(TextOptions::default(), FontDefinitions::default());
        let font = FontId::proportional(14.0);
        let texts = TABLE
            .iter()
            .flat_map(|(ru, en)| [*ru, *en])
            .chain(ICONS.iter().copied());
        for text in texts {
            for c in text.chars() {
                assert!(
                    fonts.has_glyph(&font, c),
                    "нет глифа U+{:04X} в «{text}»",
                    u32::from(c)
                );
            }
        }
    }
}
