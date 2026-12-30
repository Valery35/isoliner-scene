# Задание локальной сессии Windows · RustGIS 0.14.0

Проверь обе тестовые ветки на Windows в одном отчёте. Не меняй рабочие установки и проекты. Не публикуй сборки, не сливай ветки. Прочитай локальные RULES.md и AGENTS.md. Сохрани SHA-256 исходных данных и исполняемых файлов через Get-FileHash. Приложи host.info из [релизного RustGIS 0.14.0](https://github.com/opengeos/RustGIS/releases/tag/v0.14.0), версии Windows и Rust, git rev-parse HEAD обеих копий.

## Подготовка

В новой пустой папке выполни в PowerShell

```powershell
git clone --single-branch -b test/host014-route https://github.com/Valery35/routeliner-rustgis.git route
git clone --single-branch -b test/host014-traces https://github.com/Valery35/isoliner-scene.git scene
Push-Location route
cargo test --locked
cargo build --locked
Pop-Location
Push-Location scene
cargo test --locked -p isoliner-rustgis
cargo build --locked -p isoliner-rustgis
Pop-Location
New-Item -ItemType Directory -Path route-test/bin,scene-test/bin
Copy-Item route/plugin.json route-test/
Copy-Item route/target/debug/routeliner-rustgis.exe route-test/bin/
Copy-Item scene/apps/isoliner-rustgis/plugin.json scene-test/
Copy-Item scene/target/debug/isoliner-rustgis.exe scene-test/bin/
```

При ошибке останови соответствующий шаг и приложи лог. Используй rustgis-cli.exe run --plugin с полным путём к route-test или scene-test, --project с входной копией, --cmd с аргументом gp.run и --save с новым путём .rgis. Передавай JSON одним аргументом без потери кавычек, например через Python subprocess.run со списком аргументов. Повтори через ленту в отдельном тестовом профиле. Укажи отдельно результат CLI и интерфейса.

Если доступен RustGIS-014-ZM-patches.zip, используй копии route.gpkg и traces/{geom,attr,zero,missing}.rgis. Иначе создай следующие контрольные слои. Перед запуском сверь их через host.features с measures:true и verticalCrs:true. Если данные уже на входе отличаются, зафиксируй это отдельно. Все выходные пути должны быть новыми, включая повторные прогоны.

## Routeliner 0.2.7 · 1.02

Слой route, rid=A, EPSG:32637, вертикальная EPSG:5773, метры вверх. LINESTRING ZM (500000 6200000 0 1200, 500010 6200000 105 1215).

```text
gp.run={"tool":"plugin:routeliner/check-routes","params":{"routes":"route","route_id":"rid","use_z":true,"reverse":false}}
```

- Ожидаются rl_xy=10 м, rl_xyz=105.47511555 м с допуском 0.001 м, rl_m_from=1200, rl_m_to=1215, rl_m_delta=15. При reverse=true развернутся вершины вместе с Z и M, разность станет −15.
- Отдельно запусти XYM без Z с M=[null,0]. Не должно появиться выдуманной высоты, пропуск отличается от нуля. Проверь отказ при одном M на две вершины и укажи, где сработала проверка. Без opt-in host.features не должен возвращать M.

## Isoliner3D 0.7.4 · 2.17

Слой collars, hole=a, eoh=10, other=777. EPSG:32640, POINT Z (500000 6300000 112), вертикальная EPSG:5773, метры вверх. Сначала сохрани и переоткрой саму точку и экспортируй её в новый GeoPackage. Проверь z=1 и POINT Z с 112 в геометрии (#5596).

```text
gp.run={"tool":"plugin:isoliner3d/desurvey-holes","params":{"collars":"collars","hole":"hole","eoh":"eoh","step":5}}
```

- Вертикальная скважина без инклинометрии даёт Z 112, 107, 102 и сохраняет EPSG:5773.
- Добавь в params поле "zfield":"other". Ожидаются 777, 772, 767 и unknown для вертикальной системы.
- Повтори без zfield при Z=0. Ожидаются 0, −5, −10. При XY без высоты и без распознаваемого поля высоты нужен явный отказ без создания трассы.
- Для обоих инструментов проверь отказ на локальной ENGINEERING без геопривязки.

## Отчёт

После каждого успешного запуска закрой проект, открой заново, прочитай результат через host.features с обоими флагами. Экспортируй выходной слой через share.exportLayer в отдельный новый GeoPackage и заново открой файл. Сверь геометрию, порядок вершин, CRS и поля независимо через GDAL.

```powershell
ogrinfo -ro -al output.gpkg
ogrinfo -ro output.gpkg -sql "SELECT table_name, geometry_type_name, srs_id, z, m FROM gpkg_geometry_columns"
```

Проверь WKB с Z/M, включая NULL и ноль. Сопоставь исходные SHA-256 до и после. Верни по каждому случаю ожидаемое и фактическое, первую стадию расхождения, команды, логи, пути к .rgis и .gpkg. Отдели ошибки хоста от ошибок расширений. Невыполненные проверки перечисли отдельно.
