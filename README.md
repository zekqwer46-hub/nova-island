# NOVA Island

Нативная интерактивная панель для **KDE Plasma 6 / Wayland**. Первая версия для CachyOS и Arch Linux. Rust управляет состоянием панели, таймерами, IPC, анимацией и системными событиями. Qt 6 Widgets и QPainter рисуют интерфейс, LayerShellQt размещает поверхность в KWin. Веб-движка нет.

## Запуск

Нужны Plasma 6, Wayland и Rust Stable с поддержкой edition 2024. В Arch с установленным rustup вместо пакета rust выберите стабильный toolchain.

```sh
sudo pacman -S --needed base-devel git rust qt6-base qt6-svg layer-shell-qt kwindowsystem kglobalaccel
git clone https://github.com/zekqwer46-hub/nova-island.git
cd nova-island
cargo build --release --locked
./target/release/nova-island
```

**Пакет Arch.** Для VCS-сборки скопируйте PKGBUILD в отдельный каталог. Makepkg использует каталог src для распаковки, поэтому запускайте его вне дерева Rust.

```sh
mkdir -p ../nova-package
cp PKGBUILD ../nova-package/
(cd ../nova-package && makepkg -si)
```

Запускайте приложение от обычного пользователя. Повторный запуск переключает панель. Для удаления сначала отключите автозапуск в настройках, затем выполните `nova-island --quit` и `sudo pacman -R nova-island-git`. Настройки останутся в `~/.config/nova-island/config.json`. Автозапуск использует `~/.config/autostart/nova-island.desktop` с учётом XDG_CONFIG_HOME.

## Управление

- Нажмите на островок, чтобы развернуть его. Нажмите на заголовок или стрелку, чтобы свернуть. Кнопка питания завершает NOVA.
- Правая кнопка открывает настройки. Там можно выбрать монитор, край экрана, язык, тему и сочетание клавиш. Применённый импорт может включить автозапуск. Используйте доверенные JSON-файлы.
- Колесо меняет громкость. В «Пульте» доступны звук и микрофон через wpctl, яркость PowerDevil, Wi-Fi через nmcli, Bluetooth через bluetoothctl и профили через powerprofilesctl. Кнопка с названием аудиовыхода выбирает его. Стрелка перебирает выходы. «Не беспокоить» включает собственный запрет уведомлений на время работы приложения.
- В «Обзоре» отображаются события и приоритетный плеер MPRIS. Нажатие на шкалу перематывает трек, если плеер это поддерживает. Обложки загружаются из локального файла или по HTTPS с адреса плеера. Волна показывает состояние воспроизведения, без анализа звукового сигнала.
- «Таймеры» поддерживают параллельный отсчёт и секундомеры. Pomodoro запускает 25 минут работы, затем 5 минут отдыха. Для произвольной длительности используйте [IPC](API.md).
- «Система» читает /proc и sysfs, пока вкладка открыта. На графике сети показано суммарное получение данных по интерфейсам, кроме loopback. Диски показывают сумму чтения и записи. Для скоростей нужны две выборки. Нет датчика — нет графика.
- Дублирование уведомлений выключено по умолчанию. При включении NOVA регистрирует наблюдателя KDE. Службой уведомлений остаётся Plasma. В приватном режиме видны только приложение и значок. В обычном режиме доступны до трёх подписанных действий. На экране показывается последнее событие, истории нет.

## Игры и расширения

GameMode подключается при наличии gamemoded. Для распознавания окон Steam с классом steam_app_… установите необязательный скрипт из корня проекта через `kpackagetool6 --type KWin/Script -i kwin` и включите NOVA Island • Fullscreen в настройках сценариев KWin. Скрипт сообщает о смене активного окна и полноэкранного режима. При активном игровом режиме и полноэкранном окне панель скрывается. Удаление сценария — `kpackagetool6 --type KWin/Script -r nova-island-fullscreen`.

[Протокол IPC и обёртка для агентов](API.md) позволяют отправлять задачи Codex, Ollama, ход загрузок и FPS. Автоматического чтения журналов агентов, браузерных загрузок и MangoHud в этой версии нет. Агенты, загрузчики и игры должны передавать события. Поддерживаются реальные проценты и задания без известного прогресса.

## Сборка и проверка

```sh
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
NOVA_PROFILE=1 QT_LOGGING_RULES=default.info=true ./target/release/nova-island
```

См. [локальные измерения](TESTING.md). На других композиторах работа не проверялась. Для размытия нужен соответствующий эффект KWin. Сила размытия определяется композитором. В настройках NOVA доступно включение и отключение эффекта.

## English

NOVA Island is a native Rust and Qt 6 panel for Plasma Wayland. Build on Arch with the commands above. Click to open, right-click for preferences, scroll to adjust volume. Select English in the first preferences tab. Use the [local API](API.md) for integrations. This is a preview release. See [testing notes](TESTING.md) for limitations.

MIT · [License](LICENSE)
