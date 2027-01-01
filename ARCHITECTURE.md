# Устройство WinKIK

Один Cargo workspace, два основных исполняемых файла. Собирать из корня с Cargo.lock и .cargo/config.toml. Общие зависимости Windows используют `windows` и `windows-core` 0.62.2. Низкоуровневый слой WinRust также использует `windows-sys` 0.61.2. Версия Windows SDK устанавливается отдельно. Для перехода на API 0.100+ потребуется совместная миграция Win32 и WinRT во всех затронутых крейтах.

| Модуль | Точки входа и ответственность |
| --- | --- |
| WinKIK Core | `crates/winkik-core/src/lib.rs` задаёт запросы Home, Folder, Reveal и запускает независимый дочерний процесс. Это библиотека без фоновой службы. |
| WinKIK Shell | `smooth/crates/shell/src/main.rs` обрабатывает запуск. В `app.rs` находится управление панелью, в `guard.rs` — восстановление через дополнительные процессы того же EXE. |
| Системные действия | `smooth/crates/platform/src/keys.rs` передаёт Win+E через `shell/src/input.rs`. Меню, поиск, запуск Explorer и показ файла сходятся в `shell/src/acts.rs`. Настройка приложения находится в `shell/src/views/settings.rs`. |
| Модель и отрисовка | `smooth/crates/core` содержит конфигурацию, модели и переводы. `platform` связывает их с Windows. `compose`, `motion` и `shapes` отвечают за графику и движение. |
| WinKIK Explorer | `winrust/plugins/rust-explorer/src/main.rs` запускает файловое окно, `startup.rs` принимает путь или --select и передаёт запрос существующему окну. Режим --desktop отключён. |
| Общий код WinRust | `winrust/common`, `winrust/locales`, `winrust/assets/icons/explorer` и `winrust/plugins/rust-explorer/picker` содержат библиотеки, переводы, значки и диалоги выбора файлов. |

## Граница процессов

Shell выбирает явно настроенный менеджер или соседний winkik-explorer.exe. Core передаёт пути через отдельные аргументы процесса без командного интерпретатора. Сторонний менеджер при запросе Reveal получает родительскую папку. Если создать процесс не удалось, Shell использует системное действие. Запуск без ожидания завершения не подтверждает, что окно успешно отобразилось.

Основные настройки Shell находятся в `%LOCALAPPDATA%\WinKIK`, Explorer — в `%APPDATA%\WinKIK\Explorer`. Для тестового профиля Shell можно задать `WINKIK_HOME`. Путь к каталогу не отключает привязку данных буфера обмена к пользователю Windows. Для тестов используйте демонстрационные данные. Общие модули WinRust по-прежнему могут читать системные параметры и настройки WinRust, включая язык, стили и дополнительные параметры Explorer.

## Проверки для Windows

```powershell
cargo build --locked --workspace
cargo test --locked --workspace --no-run
cargo test --locked -p winkik-core -p smooth-core -p smooth-motion -p smooth-shapes -p winkik-shell
cargo test --locked -p smooth-platform --lib -- keys::
cargo test --locked -p winkik-explorer -- startup:: start_args_selects new_window_keeps a_zip_on_the_command_line a_tab_request runtime_guard::
cargo clippy --locked -p winkik-core --all-targets -- -D warnings
cargo fmt -p winkik-core --check
cargo tree --locked --workspace -i windows --depth 1
.\target\debug\winkik-shell.exe --render settings-general target\settings-ru.png ru scroll=410
```

Внеэкранный рендер использует демонстрационные данные. Установку и удаление, остановку процесса для проверки Guard, восстановление после перезапуска Explorer и взаимодействие с другими оболочками проверяйте в отдельном тестовом сеансе Windows 11.

## Дальнейшее развитие

Следующие задачи — единое оформление, выбор источников поиска без отключения Windows Search и общие профили. Для WinKIK Monitor предполагаются основа WinRust и библиотека winkik-metrics. Argus служит техническим ориентиром. Подключение KIKMessage, лаунчера и Management планируется как опциональное. Эти модули и IPC пока не реализованы.
