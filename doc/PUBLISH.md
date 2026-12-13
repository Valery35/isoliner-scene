# Публикация выпусков Isoliner Scene

Журнал публикаций программы Isoliner Scene. Заведён 13 ноября 2026
года. Общие правила и группы площадок - журнал
`C:\Dev\planetx-lite\doc\PUBLISH.md` и навык `publish-release`, о модуле -
`C:\Dev\qgis-isoliner3d\doc\PUBLISH.md`.

## Правила

- Тег выпуска с буквой `v`: `v0.4.0`. Выпуск расширения для RustGIS -
  своим тегом `rustgis-v<номер>` в этом же хранилище, его ведёт
  подсессия RustGIS.
- К выпуску прикрепляется `isoliner-scene-<номер>-windows-x64.zip`:
  `bin/isoliner-scene.exe`, `LICENSE`, `README.md`, `scene_demo.i3dscene`.
  С 0.4.0 расширения для RustGIS в архиве нет, оно в своём выпуске.
- Страница программы и браузерная версия (GitHub Pages) обновляются
  сами по отправке `main`.
- Dropbox `ИИ\Isoliner3D` - архив последнего выпуска, прежние в `arhiv`.
- Посты пишет сессия Isoliner Scene сама, сверяясь с модулем
  и подсессией RustGIS, чтобы не было двойных. Тексты -
  `site/posts_<номер>_social.md`.

## Журнал

### Isoliner3D для RustGIS 0.6.0 - 16 ноября 2026 года

Тег `rustgis-v0.6.0`, по слову автора «Давай сам командуй» (через рабочее
место и основную сессию). Нужен RustGIS 0.7.0, сцена из слоёв карты в её
системе координат через `host.features` с `crs`, без промежуточного
Shapefile, крейт rustgis-kit 0.1.12. Пакет собран на GitHub по тегу
(SHA-256 b0ab3686...eeae3). Тексты - `site/release_rustgis_0.6.0.md`,
`site/posts_rustgis_0.6.0_social.md`, обе проверки текстов чистые.
Перечитывание открытой сцены по событию слоёв в окне RustGIS не
проверялось - открытый проект автора не трогали.

| Площадка | Запись |
|---|---|
| GitHub | https://github.com/Valery35/isoliner-scene/releases/tag/rustgis-v0.6.0 - пакет и руководство RU и EN |
| Dropbox | `ИИ\Isoliner3D\isoliner3d-0.6.0.rgplugin`, 0.4.0, 0.5.0 и 0.5.1 в `arhiv` |
| RustGIS автора | установлено 0.6.0 (`rustgis-cli plugins install`) |
| Mastodon | https://en.osm.town/@Vaery35/117627547800541462 |
| X | https://x.com/Valery35/status/2122397546941427977 |
| LinkedIn | https://www.linkedin.com/feed/update/urn:li:activity:7528163598150561792/ |
| Facebook | https://www.facebook.com/valery35/posts/pfbid0Ua421X1ZaUCKsL8foNLmJ59FQDQnThYdjwmcpXYA9k9qwAys5nBHAWN5Sqh66wrXl |
| ВК | https://vk.ru/wall-241229428_85 |
| Telegram | кнопка приходит автору от сценария выпуска |
| Сайт informpp.ru | основная сессия |

### Isoliner3D для RustGIS 0.5.1 - 14 ноября 2026 года

Тег `rustgis-v0.5.1`, по слову автора «К утру перепубликуй» и «Да, всегда»
(установка в его RustGIS). Своя вкладка ленты, поля входа в итогах,
несколько полей в 2.18. Пакет собран на GitHub по тегу
(`.github/workflows/rustgis-release.yml`) - машина сборки сбоила (rustc
падал с ошибкой доступа к памяти, синий экран), две местные сборки
разошлись. Тексты постов - `site/posts_rustgis_0.5.1_social.md`.

| Площадка | Запись |
|---|---|
| GitHub | https://github.com/Valery35/isoliner-scene/releases/tag/rustgis-v0.5.1 - пакет и руководство RU и EN, «Latest» у v0.4.0, SHA-256 пакета cd779c95...a1db |
| Dropbox | `ИИ\Isoliner3D\isoliner3d-0.5.1.rgplugin`, 0.5.0 в `arhiv` |
| RustGIS автора | установлено 0.5.1 (`rustgis-cli plugins install`) |
| Mastodon | https://en.osm.town/@Vaery35/117612927483636123 |
| X | https://x.com/Valery35/status/2122094829282763164 (16 ноября) |
| LinkedIn | https://www.linkedin.com/feed/update/urn:li:activity:7527860695745327104/ (16 ноября) |
| Facebook | https://www.facebook.com/valery35/posts/pfbid0o59i1hPwu32bwHBpxjwKbGWvsnAnKHqB1K7RnN6o2WuPaq4BN6McLUQpCx7dzWdjl (16 ноября) |
| ВК | https://vk.ru/wall-241229428_83 (16 ноября, со снимком вкладки) |
| Telegram | текст в файле постов, выкладывает автор |
| Сайт informpp.ru | основная сессия |

### Isoliner3D для RustGIS 0.5.0 - 13 ноября 2026 года

Тег `rustgis-v0.5.0`, по слову автора «Выпускай всюду» и «выкладывай»
(крейт rustgis-kit на GitHub). Десять инструментов, цепочки итогов,
объёмные итоги в окне сцены, общая часть - крейт
https://github.com/Valery35/rustgis-kit (тег v0.1.0). Изменения -
`apps/isoliner-rustgis/CHANGELOG.md`, тексты постов -
`site/posts_rustgis_0.5.0_social.md`. Посты свои, у сцены в этот день
постов о RustGIS 0.5.0 нет.

| Площадка | Запись |
|---|---|
| GitHub | https://github.com/Valery35/isoliner-scene/releases/tag/rustgis-v0.5.0 - `isoliner3d-0.5.0.rgplugin`, руководство RU и EN, метка «Latest» оставлена у v0.4.0 |
| Dropbox | `ИИ\Isoliner3D\isoliner3d-0.5.0.rgplugin`, 0.4.0 в `arhiv` |
| Mastodon | https://en.osm.town/@Vaery35/117609551353054410 |
| X | https://x.com/Valery35/status/2121245718400618851 |
| LinkedIn | https://www.linkedin.com/feed/update/urn:li:activity:7527011589795962880/ |
| Facebook | https://www.facebook.com/valery35/posts/pfbid0wrwce3ac1RkWiDxBb8suq8iEMqDPJ13Ucbh8jNLvwGkmJyGAQfN1R4Ux3sDwpD3Ll |
| ВК | https://vk.ru/wall-241229428_74 (запись на стене) |
| Telegram | бот поста не ставит, текст в файле постов, выкладывает автор |
| Сайт informpp.ru | обновляет основная сессия |

### Isoliner3D для RustGIS 0.4.0 - 13 ноября 2026 года

Первый выпуск расширения, тег `rustgis-v0.4.0`. Сцена из слоёв проекта
в системе координат карты, инструменты 2.24 и 2.17 в панели RustGIS,
руководство. Изменения - `apps/isoliner-rustgis/CHANGELOG.md`. Своих
постов нет: расширение объявлено общими постами Isoliner Scene 0.4.0
(`site/posts_0.4.0_social.md`), сайт обновляет основная сессия.

| Площадка | Запись |
|---|---|
| GitHub | https://github.com/Valery35/isoliner-scene/releases/tag/rustgis-v0.4.0 - `isoliner3d-0.4.0.rgplugin`, руководство RU и EN, метка «Latest» оставлена у v0.4.0 |
| Dropbox | `ИИ\Isoliner3D\isoliner3d-0.4.0.rgplugin` |
| Посты | общие с Isoliner Scene 0.4.0 |

### 0.4.0 - 13 ноября 2026 года

Окно сцены одно на линейку (крейт `scene-app`): Isoliner Scene и
расширение Isoliner3D для RustGIS 0.4.0. Поле «Система координат сцены».
Тексты постов - `site/posts_0.4.0_social.md`.

| Площадка | Запись |
|---|---|
| GitHub | https://github.com/Valery35/isoliner-scene/releases/tag/v0.4.0 |
| Pages | обновлено по отправке `main` |
| Dropbox | `ИИ\Isoliner3D`, 0.3.0 в `arhiv` |
| Mastodon | https://en.osm.town/@Vaery35/117608812198026931 |
| X | https://x.com/Valery35/status/2121198428432527644 |
| LinkedIn | https://www.linkedin.com/feed/update/urn:li:activity:7526964318303842306/ |
| Facebook | https://www.facebook.com/valery35/posts/pfbid0AgZ9dEUChtfR3dw54Zv1oHCFjcSnwsk5DTgUyKihfHnTvadngVXGzqfjpGqvFEbPl |
| ВК | https://vk.ru/wall-241229428_73 (запись на стене) |
| Telegram | бот поста не ставит, пост выкладывает автор сам |
| Сайт informpp.ru | обновляет основная сессия |

Посты общие для сцены и расширения RustGIS, у подсессии своих нет.

### 0.3.0 - 13 ноября 2026 года

По слову автора только GitHub и Dropbox, без постов.

| Площадка | Запись |
|---|---|
| GitHub | https://github.com/Valery35/isoliner-scene/releases/tag/v0.3.0 |
| Dropbox | `ИИ\Isoliner3D`, 0.2.0 в `arhiv` |

### 0.2.0 - 13 ноября 2026 года

| Площадка | Запись |
|---|---|
| GitHub | https://github.com/Valery35/isoliner-scene/releases/tag/v0.2.0 |
| Dropbox | `ИИ\Isoliner3D` |
| Посты | сделала сессия модуля вместе с постами модуля 1.5.1 |

### Общий выпуск руководств, 13 декабря 2026 года

[Выпуск на GitHub](https://github.com/Valery35/Valery35/releases/tag/manuals-2026-12-13) · [Комплект PDF и HTML](https://github.com/Valery35/Valery35/releases/download/manuals-2026-12-13/InformPP-GIS-Manuals-2026-12-13.zip)

13 вариантов программ, 13 русских и 12 английских руководств. К существующим выпускам добавлены PDF. Файлы программ и номера версий сохранены.

[VK](https://vk.ru/wall-241229428_92) · [Mastodon](https://en.osm.town/@Vaery35/117776469438005681) · [X](https://x.com/Valery35/status/2131928284867052014) · [Facebook](https://www.facebook.com/valery35/posts/pfbid036N3NWN7a7KupTTgXxPSyTRpkXcHL1h4Q2GKUAxy8srP2hiEe1WcFYWXzcY7sCPsjl) · [Telegram](https://t.me/qgis_isolines/272) · [LinkedIn](https://www.linkedin.com/feed/update/urn:li:activity:7537693988284461057/)

Telegram @rustgis не принял анонс. Бот не входит в канал.

- Isoliner3D-RustGIS 0.7.2 · [PDF RU](https://github.com/Valery35/isoliner-scene/releases/download/rustgis-v0.7.2/Isoliner3D-RustGIS.pdf) · [PDF EN](https://github.com/Valery35/isoliner-scene/releases/download/rustgis-v0.7.2/Isoliner3D-RustGIS_en.pdf)
- Isoliner-Scene 0.5.1 · [PDF RU](https://github.com/Valery35/isoliner-scene/releases/download/v0.5.1/Isoliner-Scene.pdf) · [PDF EN](https://github.com/Valery35/isoliner-scene/releases/download/v0.5.1/Isoliner-Scene_en.pdf)
