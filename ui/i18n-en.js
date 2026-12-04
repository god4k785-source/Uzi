/* Uzi — English UI translation layer.
   Translates all visible Russian text (static and dynamically rendered) when English is selected,
   and restores the original Russian text when switching back. */
(function () {
  'use strict';
  const DICT = {
 "(~25 секунд).": "(~25 seconds).",
 ", 512 МБ памяти на стресс-задержки и выполнит запись/чтение": ", 512 MB of memory for stress latency, and will read/write",
 "1 ГБ на SSD": "1 GB on the SSD",
 "100% всех потоков CPU": "100% of all CPU threads",
 "Хардкор-бенчмарк Uzi задействует": "Uzi Hardcore Benchmark will use",
 "144 Гц": "144 Hz",
 "165 Гц": "165 Hz",
 "180 Гц": "180 Hz",
 "240 Гц": "240 Hz",
 "4:3 Киберспорт (1280 × 960)": "4:3 Esports (1280 × 960)",
 "Искать программы...": "Search programs...",
 "Искать программу...": "Search programs...",
 "Поиск процессов или PID...": "Search processes or PID...",
 "Ёлка": "Tree",
 "Корона": "Crown",
 "Лиса": "Fox",
 "Молния": "Lightning",
 "С Новым Годом!": "Happy New Year!",
 "Санта": "Santa",
 "Снежинка": "Snowflake",
 "EAC Safe • Низкий инпут-лаг": "EAC Safe • Low input lag",
 "MMCSS + Оптимизация кадров": "MMCSS + Frame optimization",
 "MMCSS Приоритет": "MMCSS Priority",
 "NVMe | Журнал NVMe Health": "NVMe | NVMe Health Log",
 "Pagefile 8192 МБ": "Pagefile 8192 MB",
 "SMART, NVMe Health Log 0x02 и данные Windows о состоянии накопителей": "SMART, NVMe Health Log 0x02 and Windows drive health data",
 "АКТИВНАЯ ПОДПИСКА": "ACTIVE SUBSCRIPTION",
 "Аватарка профиля": "Profile avatar",
 "Авто-настройка 6 игр": "Auto-Tune 6 Games",
 "Автозагрузка": "Startup",
 "Автоопределение установленных игр, профили NVIDIA, фильтры и приоритет CPU (безопасно для Vanguard/EAC)": "Auto-detect installed games, NVIDIA profiles, filters and CPU priority (Vanguard/EAC safe)",
 "Активация лицензионного ключа": "License key activation",
 "Активен сейчас": "Active now",
 "Активировать": "Activate",
 "Активировать ключ": "Activate key",
 "Анализ": "Analyze",
 "Анализ и удаление временных файлов и кэшей": "Analyze and remove temporary files and caches",
 "Античит и BIOS / UEFI": "Anti-Cheat & BIOS / UEFI",
 "Аппаратные прерывания": "Hardware Interrupts",
 "Базовая диагностика и контроль системы": "Basic diagnostics and system control",
 "Базовый доступ": "Basic access",
 "Безопасно очищает DXCache NVIDIA, AMD и DirectX.": "Safely clears NVIDIA, AMD and DirectX DXCache.",
 "Бенчмарк производительности": "Performance benchmark",
 "Быстрая настройка Windows и служб в один клик": "One-click Windows and services optimization",
 "Быстрая установка популярных приложений через Winget": "Fast installation of popular apps via Winget",
 "Быстрое ускорение": "Quick Boost",
 "Быстрое ускорение Uzi": "Uzi Quick Boost",
 "Быстрые действия для восстановления системных компонентов": "Quick actions to repair system components",
 "Быстрые действия для восстановления и тюнинга": "Quick actions for system repair and tuning",
 "Быстрые пресеты": "Quick presets",
 "Бэкап и Откат": "Backup & Rollback",
 "Бэкап и Логи": "Backup & Logs",
 "ВИДЕОКАРТА": "GPU",
 "ВСЕГО ПРОЦЕССОВ": "TOTAL PROCESSES",
 "Версия": "Version",
 "Виртуализация": "Virtualization",
 "Включений": "Enabled",
 "Восстановить": "Restore",
 "Время работы": "Uptime",
 "Всё закрыто — Запустить": "All closed — Start",
 "Всё из Free и Plus + Личный кабинет": "Everything from Free and Plus + Account page",
 "Выберите подходящий уровень оптимизации и активируйте ключ": "Choose your optimization tier and activate a license key",
 "Выберите уровень оптимизации и нужные модули": "Choose the optimization tier and the modules you need",
 "Выбрать SCEWINx64.exe": "Select SCEWINx64.exe",
 "Высокий приоритет + Affinity": "High priority + Affinity",
 "Высота": "Height",
 "Готов к запуску": "Ready to start",
 "Готово": "Done",
 "Графика": "Graphics",
 "Действие": "Action",
 "Джиттер": "Jitter",
 "Диагностика маршрута и потерь": "Route and packet loss diagnostics",
 "Диагностика, SMART дисков, тест сети и базовый буст. Активируйте ключ для доступа к Личному кабинету и PRO-функциям.": "Diagnostics, drive SMART, network test and basic boost. Activate a key to unlock the Account page and PRO features.",
 "Диагностика, SMART дисков, тест сети и базовый буст. Активируйте ключ для доступа к Личному кабинету.": "Diagnostics, drive SMART, network test and basic boost. Activate a key to unlock the Account page.",
 "Диски": "Drives",
 "Дисплей": "Display",
 "Для точного результата и чтобы ничего не зависло, закройте браузер, игры, Discord/OBS и торренты.": "For an accurate result and to avoid freezes, close your browser, games, Discord/OBS and torrents.",
 "Доступ к Личному кабинету": "Access to the Account page",
 "Доступен только с активной подпиской Plus или Max": "Available only with an active Plus or Max subscription",
 "Доступен только с активной подпиской Uzi Plus или Max": "Available with an active Uzi Plus or Max subscription",
 "Доступно всем (включая FREE) — можно выключить в любой момент": "Available to everyone (including FREE) — can be turned off at any time",
 "Загрузите свою картинку или выберите праздничную иконку": "Upload your own picture or choose a festive icon",
 "Загрузить фото": "Upload photo",
 "Загрузка автозагрузки...": "Loading startup items...",
 "Загрузка бэкапов...": "Loading backups...",
 "Загрузка процессов...": "Loading processes...",
 "Загрузка списка программ...": "Loading program list...",
 "Загрузка...": "Loading...",
 "Закройте браузер, игры, OBS и тяжёлые фоновые программы. Бенчмарк нагрузит все потоки процессора на 100%, память и диск на ~25 секунд — возможны кратковременные фризы системы.": "Close your browser, games, OBS and heavy background programs. The benchmark loads all CPU threads to 100%, plus memory and disk for ~25 seconds — brief system freezes are possible.",
 "Закройте лишние приложения": "Close unnecessary apps",
 "Закрыть": "Close",
 "Запустите от имени администратора для прямого чтения часов наработки и износа NVMe.": "Run as administrator to read NVMe power-on hours and wear directly.",
 "Защита": "Protection",
 "Здоровье дисков": "Drive Health",
 "Издатель": "Publisher",
 "Изолируйте ядра CPU от фоновых задач или настройте affinity": "Isolate CPU cores from background tasks or configure affinity",
 "Имя": "Name",
 "Исправления системы": "System Fixes",
 "История всех применённых действий": "History of all applied actions",
 "Ключ привязывается к вашему устройству (HWID) после активации.": "The key is bound to your device (HWID) after activation.",
 "Ключи Uzi Plus и Uzi Max продаются на FunPay. Нажмите кнопку ниже — страница покупки откроется в браузере. После оплаты вернитесь в приложение и введите ключ в Личном кабинете.": "Uzi Plus and Uzi Max keys are sold on FunPay. Click the button below — the purchase page will open in your browser. After paying, come back to the app and enter the key in your Account page.",
 "Команда": "Command",
 "Копировать": "Copy",
 "Копировать код активации": "Copy activation code",
 "Купить ключ можно на FunPay": "You can buy a key on FunPay",
 "Купить на FunPay": "Buy on FunPay",
 "Кэш шейдеров": "Shader cache",
 "ЛИЦЕНЗИОННЫЙ КЛЮЧ": "LICENSE KEY",
 "Лицензия подтверждена": "License confirmed",
 "Личный кабинет": "Account",
 "Личный кабинет / Ключ": "Account / Key",
 "Личный кабинет открывается только после ввода действующего ключа Uzi Plus или Uzi Max.": "The Account page unlocks only after you enter a valid Uzi Plus or Uzi Max key.",
 "Личный кабинет и все PRO-функции оптимизации разблокированы.": "Account page and all PRO optimization features are unlocked.",
 "Логи изменений": "Change Logs",
 "Логические (только SMT)": "Logical (SMT only)",
 "МАТЕРИНСКАЯ ПЛАТА": "MOTHERBOARD",
 "Мои игры и Пресеты": "My Games & Presets",
 "Мои игры": "My Games",
 "Мониторинг NVMe / SSD SMART": "NVMe / SSD SMART monitoring",
 "Мониторинг ОЗУ, очистка Standby RAM и управление процессами": "RAM monitoring, Standby RAM cleaning and process management",
 "Мониторинг отклика и процессов": "Responsiveness and process monitoring",
 "Мышь 1:1 Raw Input": "1:1 Mouse Raw Input",
 "Мышь 1:1 и базовые фиксы": "1:1 mouse and basic fixes",
 "Нажмите «Запустить проверку сети» для замера задержки...": "Click “Run network check” to measure latency...",
 "Найдено мусора": "Junk found",
 "Настройка MSI Mode для видеокарт, сетевых и USB-контроллеров": "Configure MSI Mode for GPUs, network and USB controllers",
 "Настройка MSI Mode для видеокарт, сетевых и USB контроллеров": "Configure MSI Mode for GPUs, network and USB controllers",
 "Не пройден": "Not taken",
 "Нужен ещё ключ или другой тариф?": "Need another key or plan?",
 "ОЗУ И BIOS": "RAM & BIOS",
 "Область": "Scope",
 "Ожидание": "Waiting",
 "Определение...": "Detecting...",
 "Оптимизация автозагрузки и служб": "Startup and services optimization",
 "Оптимизация применена. Чтобы системные параметры ядра, сети и задержек вступили в силу, рекомендуется перезагрузить ПК.": "Optimization applied. To make the kernel, network and latency settings take effect, restarting your PC is recommended.",
 "Остаток ресурса": "Remaining life",
 "Открыть бэкапы": "Open backups",
 "Отмена": "Cancel",
 "Очистить": "Clear",
 "Очистить Standby RAM": "Clear Standby RAM",
 "Очистить выбранное": "Clean Selected",
 "Очистка Standby RAM и кэша шейдеров": "Standby RAM and shader cache cleanup",
 "Очистка системы": "System Cleanup",
 "Ошибки медиа": "Media errors",
 "ПРОЦЕССОР": "CPU",
 "Память": "Memory",
 "Перезагрузить в BIOS (UEFI)": "Reboot to BIOS (UEFI)",
 "Перезагрузить компьютер?": "Restart the computer?",
 "Перезагрузить компьютер сейчас для полного применения?": "Restart your computer now to fully apply the changes?",
 "Перезагрузить сейчас": "Restart now",
 "Перейти": "Open",
 "Пинг": "Ping",
 "По умолчанию": "Default",
 "Повышает приоритет игровых потоков и GPU.": "Raises the priority of game threads and the GPU.",
 "Позже": "Later",
 "Полностью убирает акселерацию мыши в реестре.": "Completely removes mouse acceleration in the registry.",
 "Полный доступ ко всем возможностям Uzi": "Full access to all Uzi features",
 "Потери": "Loss",
 "Потоки CPU": "CPU threads",
 "Пресет игры": "Game preset",
 "Привязан к устройству": "Bound to this device",
 "Применить": "Apply",
 "Применить все FPS-твики": "Apply All FPS Tweaks",
 "Применить выбранное": "Apply selected",
 "Применить пресет (NVIDIA + Приоритет)": "Apply preset (NVIDIA + Priority)",
 "Приобрести ключ": "Buy key",
 "Проверка Anti-Cheat (TPM / Secure Boot)": "Anti-Cheat check (TPM / Secure Boot)",
 "Проверка параметров безопасности UEFI/BIOS и ОС для запуска античита": "UEFI/BIOS and OS security checks for running anti-cheat",
 "Проверка параметров безопасности, TPM 2.0 и BIOS / UEFI (SCEWIN)": "Security, TPM 2.0 and BIOS / UEFI (SCEWIN) check",
 "Программа": "Program",
 "Программы": "Apps",
 "Программы в автозапуске Windows (HKCU / HKLM)": "Windows startup programs (HKCU / HKLM)",
 "Профили 6 киберспортивных игр": "Profiles for 6 esports games",
 "Процессор": "CPU",
 "Процессы": "Processes",
 "Размер": "Size",
 "Расширенные инструменты настройки Windows": "Advanced Windows tuning tools",
 "Резервация ядер": "Core Parking",
 "Резервные копии реестра и питания": "Registry and power backups",
 "СВОБОДНО ОЗУ": "FREE RAM",
 "Сбрасывает DNS-кэш, Winsock и лимиты QoS.": "Resets the DNS cache, Winsock and QoS limits.",
 "Сброс": "Reset",
 "Сброс сети / Winsock": "Network / Winsock reset",
 "Сбросить ключ": "Reset key",
 "Сведения о системе": "System information",
 "Сервер": "Server",
 "Сетевой адаптер": "Network adapter",
 "Сеть": "Network",
 "Системный том C:": "System volume C:",
 "Сканирование PCI-устройств...": "Scanning PCI devices...",
 "Сканирование дисков...": "Scanning drives...",
 "Сканирование...": "Scanning...",
 "Снимки реестра и схем электропитания": "Registry and power scheme snapshots",
 "Создайте точку отката или сбросьте ключ на этом компьютере.": "Create a restore point or reset the key on this computer.",
 "Создать бэкап": "Create Backup",
 "Сохранить": "Save",
 "Список установленного ПО на вашем ПК": "List of software installed on your PC",
 "Стабильность соединения, пинг, джиттер и статус Anti-Cheat": "Connection stability, ping, jitter and Anti-Cheat status",
 "Статус": "Status",
 "Стресс-тест ПК": "PC stress test",
 "Тариф: FREE": "Plan: FREE",
 "Тарифы": "Plans",
 "Твики системы": "System tweaks",
 "Твики системы + HAGS GPU": "System tweaks + HAGS GPU",
 "Температура": "Temperature",
 "Тестовые серверы": "Test servers",
 "Технические параметры SMART": "SMART technical parameters",
 "Требуется платная подписка": "Paid subscription required",
 "Управление UEFI и NVRAM": "UEFI & NVRAM management",
 "Управление профилем и бэкапами": "Profile and backup management",
 "Управление разрешением и частотой обновления монитора": "Manage monitor resolution and refresh rate",
 "Управление схемами powercfg": "Manage Windows powercfg schemes",
 "Установить": "Install",
 "Установленные программы": "Installed Programs",
 "Файл снимка": "Snapshot file",
 "Физические (без SMT)": "Physical (no SMT)",
 "Фиксированный файл подкачки против микрофризов.": "Fixed page file against micro-stutters.",
 "Хардкор-бенчмарк": "Hardcore Benchmark",
 "Хорошо": "Good",
 "Частота (Гц)": "Refresh rate (Hz)",
 "Ширина": "Width",
 "Экспорт NVRAM": "Export NVRAM",
 "Экстремальный 100% стресс-тест CPU, пропускной способности ОЗУ и NVMe SSD (1 GB)": "Extreme 100% CPU, RAM bandwidth & NVMe SSD (1 GB) stress test",
 "Электропитание": "Power",
 "↻ Найти игры": "↻ Scan Games",
 "↻ Обновить": "↻ Refresh",
 "▶ Запустить проверку сети": "▶ Run network check",
 "▶ Запустить тест": "▶ Run Benchmark",
 "⚙ Настройки NVIDIA 3D & Драйвер": "⚙ NVIDIA 3D & Driver settings",
 "⚠ Внимание перед запуском:": "⚠ Before you start:",
 "⚡ Плавные анимации": "⚡ Smooth animations",
 "✓ Активна": "✓ Active",
 "✓ Выбрать все": "✓ Select all",
 "✕ Очистить все": "✕ Clear all",
 "✨ Зимнее свечение интерфейса": "✨ Winter interface glow",
 "❄️ Оформление и Новогодний вайб": "❄️ Appearance & New Year vibe",
 "🌨️ Новогодний снегопад": "🌨️ New Year snowfall",
 "🎄 Гирлянда и снежинка": "🎄 Garland and snowflake",
 "🎨 Фильтры и Чёткость (Digital Vibrance)": "🎨 Filters & Sharpness (Digital Vibrance)",
 "🚀 Параметры запуска": "🚀 Launch options",
 "Завершить": "End task",
 "Открыть пресет NVIDIA и фильтров →": "Open NVIDIA & filter preset →",
 "Ядро #": "Core #",
 "Анализ временных файлов...": "Analyzing temporary files...",
 "Схемы питания не найдены (запустите от имени администратора).": "No power schemes found (run as administrator).",
 "Устройства не найдены.": "No devices found.",
 "Установлена ✓": "Installed ✓",
 "Не найдена": "Not found",
 "Бэкапов пока нет.": "No backups yet.",
 "Записей не найдено.": "No entries found.",
 "Ничего не найдено": "Nothing found",
 "Замер пинга и проверка Anti-Cheat...": "Measuring ping and checking Anti-Cheat...",
 "Anti-Cheat и BIOS": "Anti-Cheat & BIOS",
 "• Чёткость:": "• Sharpness:",
 "Мягкий контраст без пересвета на реке и лесу": "Soft contrast without overexposure on the river and forest",
 "• Мягкий контраст без пересвета на реке и лесу": "• Soft contrast without overexposure on the river and forest",
 "• Оптимальный контраст для быстрого считывания силуэтов": "• Optimal contrast for quickly reading silhouettes",
 "• Детализация / Чёткость:": "• Detail / Sharpness:",
 "• Уменьшает размытие при движении камеры": "• Reduces blur during camera movement",
 "• Цветокоррекция:": "• Color correction:",
 "+ Чёткость": "+ Sharpness",
 "для видимости в буре": "for visibility in storms",
 "• (улучшает видимость в сумерках и пещерах)": "• (improves visibility at dusk and in caves)",
 "(улучшает видимость в сумерках и пещерах)": "(improves visibility at dusk and in caves)",
 "(высветляет тёмные углы на Mirage/Inferno)": "(brightens dark corners on Mirage/Inferno)",
 "Digital Vibrance:": "Digital Vibrance:",
 "DisablePagingExecutive (Ядро в ОЗУ)": "DisablePagingExecutive (Kernel in RAM)",
 "GPU и видео (HAGS + TdrDelay + GameDVR Off)": "GPU and video (HAGS + TdrDelay + GameDVR Off)",
 "SCEWINx64.exe импортирован": "SCEWINx64.exe imported",
 "TcpAckFrequency=1, TCPNoDelay=1, отключение P2P-раздачи обновлений и DiagTrack.": "TcpAckFrequency=1, TCPNoDelay=1, update P2P sharing and DiagTrack disabled.",
 "Win32PrioritySeparation 0x26, системный таймер, PowerThrottling Off, приоритет CSRSS/DWM.": "Win32PrioritySeparation 0x26, system timer, PowerThrottling Off, CSRSS/DWM priority.",
 "Windows не раздаёт обновления другим ПК в фоне (сеть свободна для игр).": "Windows doesn't share updates with other PCs in the background (network stays free for games).",
 "Аватарка обновлена!": "Avatar updated!",
 "Аватарка сброшена": "Avatar reset",
 "Авто-бэкап реестра перед тюнингом": "Auto registry backup before tuning",
 "Авто-приоритеты и Affinity CPU": "Auto priorities and CPU affinity",
 "Аппаратное планирование GPU (HAGS)": "Hardware-Accelerated GPU Scheduling (HAGS)",
 "Аппаратное планирование GPU, таймаут драйвера 10с и отключение оверлея.": "Hardware GPU scheduling, 10 s driver timeout and overlay disabled.",
 "Архиватор RAR / ZIP": "RAR / ZIP archiver",
 "Базовый тариф": "Basic plan",
 "Безопасный сетевой буст": "Safe network boost",
 "Бенчмарк": "Benchmark",
 "Бенчмарк завершён!": "Benchmark complete!",
 "Быстрый браузер": "Fast browser",
 "Быстрый мессенджер": "Fast messenger",
 "Быстрый редактор текста и кода": "Fast text and code editor",
 "Включает или выключает HVCI / целостность памяти.": "Turns HVCI / memory integrity on or off.",
 "Включает или отключает историю скопированных элементов Win+V.": "Turns the Win+V clipboard history on or off.",
 "Включает максимальную производительность и игровой приоритет задач.": "Enables maximum performance and game task priority.",
 "Включает полное меню правого клика Windows 11.": "Enables the full Windows 11 right-click menu.",
 "Включено": "Enabled",
 "Все FPS-твики применены! Перезагрузить ПК для полного эффекта?": "All FPS tweaks applied! Restart your PC for the full effect?",
 "Всеядный видеоплеер": "Play-anything video player",
 "Выберите хотя бы один модуль": "Select at least one module",
 "Выбор сброшен": "Selection cleared",
 "Выполнение...": "Running...",
 "Высокий приоритет CPU для CS2, Valorant, RobRun, Dota 2, Fortnite и Rust.": "High CPU priority for CS2, Valorant, RobRun, Dota 2, Fortnite and Rust.",
 "Высокий приоритет DWM": "High DWM priority",
 "Главная": "Home",
 "Голосовой и текстовый чат": "Voice and text chat",
 "Готово ✓": "Done ✓",
 "Датчики температур и вольтажей": "Temperature and voltage sensors",
 "Держит линии PCIe видеокарты и NVMe на максимальной скорости без задержек.": "Keeps the GPU and NVMe PCIe lanes at full speed with no delays.",
 "Диагностика видеокарты и VRAM": "GPU and VRAM diagnostics",
 "Драйверы и фильтры NVIDIA": "NVIDIA drivers and filters",
 "Задержки USB/PCIe и I/O буфер": "USB/PCIe latency and I/O buffer",
 "Замер пинга, джиттера и диагностика сети": "Ping and jitter test and network diagnostics",
 "Запись экрана и стриминг": "Screen recording and streaming",
 "Запретить сон USB-портов": "Disable USB port sleep",
 "Запретить фоновые UWP-приложения": "Block background UWP apps",
 "Запрещает выгружать ядро и драйверы Windows в файл подкачки.": "Prevents the Windows kernel and drivers from being paged out to disk.",
 "Запрещает выгрузку драйверов и системного ядра в файл подкачки.": "Prevents drivers and the system kernel from being paged out to disk.",
 "Запуск хардкор-бенчмарка...": "Starting hardcore benchmark...",
 "Защита на основе виртуализации (VBS)": "Virtualization-Based Security (VBS)",
 "Игровая платформа Valve": "Valve game platform",
 "Игровой квант CPU (0x26)": "Game CPU quantum (0x26)",
 "Игры": "Games",
 "Интернет TCP/IP + отключение телеметрии": "Internet TCP/IP + telemetry off",
 "Информация о процессоре и ОЗУ": "CPU and RAM information",
 "История буфера обмена": "Clipboard history",
 "Классическое контекстное меню": "Classic context menu",
 "Ключ сброшен (FREE)": "Key reset (FREE)",
 "Код активации скопирован!": "Activation code copied!",
 "Код недоступен": "Code unavailable",
 "Короткие фиксированные кванты процессора с приоритетом активного окна.": "Short fixed CPU quanta with active-window priority.",
 "Лёгкий архиватор": "Lightweight archiver",
 "Лёгкий торрент-клиент без рекламы": "Lightweight ad-free torrent client",
 "Мгновенный поиск файлов по ПК": "Instant file search on your PC",
 "Минимизировать телеметрию": "Minimize telemetry",
 "Монитор, видеокарта и аппаратное планирование (HAGS)": "Display, GPU and Hardware-Accelerated GPU Scheduling (HAGS)",
 "Мониторинг": "Monitoring",
 "Мониторинг SMART дисков": "Drive SMART monitoring",
 "Мышь 1:1 (без акселерации)": "1:1 mouse (no acceleration)",
 "Не даёт Windows снижать частоты фоновых и игровых потоков.": "Stops Windows from lowering clocks of background and game threads.",
 "Не обнаружена на ПК": "Not detected on this PC",
 "Нулевая задержка меню и окон": "Zero menu and window delay",
 "Оптимизация": "Optimization",
 "Освобождает 6–16 ГБ на системном SSD и убирает лишнюю запись на диск.": "Frees 6–16 GB on the system SSD and removes extra disk writes.",
 "Освобождает ОЗУ и диск на быстрых NVMe SSD.": "Frees RAM and disk on fast NVMe SSDs.",
 "Основное": "Main",
 "Останавливает фоновую активность встроенных приложений.": "Stops background activity of built-in apps.",
 "Останавливает фоновую службу телеметрии без влияния на сеть и обновления.": "Stops the background telemetry service without affecting network or updates.",
 "Отдельный процесс для окон Проводника": "Separate process for Explorer windows",
 "Отключает выборочную приостановку USB (мышь/гарнитура не засыпают).": "Disables USB selective suspend (mouse/headset won't go to sleep).",
 "Отключает программное сглаживание и пороги ускорения мыши.": "Disables software smoothing and mouse acceleration thresholds.",
 "Отключает программное сглаживание и ускорение мыши.": "Disables software smoothing and mouse acceleration.",
 "Отключает сон USB-портов, PCIe ASPM и увеличивает IoPageLockLimit.": "Disables USB port sleep and PCIe ASPM, and increases IoPageLockLimit.",
 "Отключает фоновую службу голосового ассистента Windows.": "Disables the Windows voice assistant background service.",
 "Отключение GameDVR": "Disable GameDVR",
 "Отключить Cortana": "Disable Cortana",
 "Отключить Fast Startup (Быстрый запуск)": "Disable Fast Startup",
 "Отключить Fullscreen Optimizations": "Disable Fullscreen Optimizations",
 "Отключить NTFS LastAccess": "Disable NTFS LastAccess",
 "Отключить NetworkThrottlingIndex": "Disable NetworkThrottlingIndex",
 "Отключить P2P-раздачу обновлений": "Disable P2P update sharing",
 "Отключить Power Throttling": "Disable Power Throttling",
 "Отключить SysMain (Superfetch)": "Disable SysMain (Superfetch)",
 "Отключить гибернацию (hiberfil.sys)": "Disable hibernation (hiberfil.sys)",
 "Отключить залипание клавиш": "Disable Sticky Keys",
 "Отключить короткие имена 8.3 (NTFS)": "Disable 8.3 short names (NTFS)",
 "Отключить отчёты об ошибках (WER)": "Disable error reporting (WER)",
 "Отключить поиск Bing в Пуске": "Disable Bing search in Start",
 "Отключить прозрачность DWM": "Disable DWM transparency",
 "Отключить службу DiagTrack": "Disable DiagTrack service",
 "Отключить уведомления Windows": "Disable Windows notifications",
 "Отключить энергосбережение PCIe ASPM": "Disable PCIe ASPM power saving",
 "Отменено": "Cancelled",
 "Очистка": "Cleanup",
 "Очистка ОЗУ...": "Clearing RAM...",
 "Параметры запуска скопированы!": "Launch options copied!",
 "Параметры не требуются (Vanguard Safe • High Priority + QoS DSCP 46)": "No parameters needed (Vanguard Safe • High Priority + QoS DSCP 46)",
 "Переводит сбор диагностических данных Windows на минимальный уровень.": "Sets Windows diagnostic data collection to the minimum level.",
 "Перезагрузка в UEFI...": "Rebooting to UEFI...",
 "Переносит планирование очереди кадров на видеокарту (HwSchMode=2).": "Moves frame queue scheduling to the GPU (HwSchMode=2).",
 "Питание High Performance + MMCSS": "High Performance power + MMCSS",
 "Повышает IoPageLockLimit для быстрого чтения текстур и карт в играх.": "Raises IoPageLockLimit for fast loading of textures and maps in games.",
 "Повышает плавность вывода кадров в оконном и безрамочном режимах.": "Improves frame pacing in windowed and borderless modes.",
 "Повышает приоритет обработки мыши и клавиатуры для минимальной задержки.": "Raises the priority of mouse and keyboard handling for minimal latency.",
 "Повышает стабильность рабочего стола и панели задач.": "Improves desktop and taskbar stability.",
 "Поиск в меню «Пуск» ищет только локально без лагов сети.": "Start menu search looks only locally, without network lag.",
 "Прерывания": "Interrupts",
 "Приватный браузер": "Private browser",
 "Приложения": "Apps",
 "Принудительный эксклюзивный полноэкранный режим для меньшего Input Lag.": "Forces exclusive fullscreen mode for lower input lag.",
 "Приоритет подсистемы ввода (CSRSS)": "Input subsystem priority (CSRSS)",
 "Разгон GPU и мониторинг FPS": "GPU overclocking and FPS monitoring",
 "Редактор кода от Microsoft": "Code editor from Microsoft",
 "Своя аватарка сохранена!": "Custom avatar saved!",
 "Скриншоты и запись GIF/MP4": "Screenshots and GIF/MP4 recording",
 "Снижает нагрузку на композитор рабочего стола и видеопамять.": "Reduces load on the desktop compositor and video memory.",
 "Снижает риск вылета видеодрайвера под высокой нагрузкой.": "Reduces the risk of video driver crashes under heavy load.",
 "Снижение задержек CPU и Input Lag": "Lower CPU latency and input lag",
 "Сокращает таймаут закрытия зависших программ и служб до 2 секунд.": "Cuts the timeout for closing hung programs and services to 2 seconds.",
 "Сохраняет точку восстановления перед применением изменений.": "Saves a restore point before applying changes.",
 "Срок: Бессрочно (Lifetime)": "Term: Lifetime",
 "Стабилизирует системный таймер для ровного фреймтайма.": "Stabilizes the system timer for even frametime.",
 "Твик применён. Перезагрузить ПК сейчас, чтобы изменение вступило в силу?": "Tweak applied. Restart your PC now to make the change take effect?",
 "Твики": "Tweaks",
 "Убирает NetworkThrottlingIndex и резерв пропускной способности QoS без потери интернета.": "Removes NetworkThrottlingIndex and the QoS bandwidth reservation without losing internet.",
 "Убирает всплывающее окно при 5-кратном нажатии Shift в играх.": "Removes the popup when Shift is pressed 5 times in games.",
 "Убирает всплывающие уведомления во время игры.": "Removes popup notifications while gaming.",
 "Убирает задержку открытия меню (MenuShowDelay=0) и анимацию сворачивания.": "Removes the menu open delay (MenuShowDelay=0) and minimize animation.",
 "Убирает лимит сетевых пакетов и выставляет SystemResponsiveness=0.": "Removes the network packet limit and sets SystemResponsiveness=0.",
 "Убирает лишние операции записи при чтении файлов на SSD.": "Removes extra write operations when reading files on SSD.",
 "Убирает фоновую запись и оверлей Xbox в играх.": "Removes background recording and the Xbox overlay in games.",
 "Убирает фоновую отправку дампов при сбоях программ.": "Removes background sending of dumps on program crashes.",
 "Увеличенный буфер ввода-вывода": "Increased I/O buffer",
 "Увеличить таймаут драйвера GPU (TdrDelay)": "Increase GPU driver timeout (TdrDelay)",
 "Удалить": "Uninstall",
 "Удалённый доступ к ПК": "Remote PC access",
 "Удалённый рабочий стол": "Remote desktop",
 "Умное управление вентиляторами": "Smart fan control",
 "Управление процессами и очистка Standby-памяти": "Process manager and Standby RAM cleaner",
 "Ускоренное завершение служб": "Faster service shutdown",
 "Ускоряет работу файловой системы с тысячами мелких файлов.": "Speeds up the file system with thousands of small files.",
 "Установка...": "Installing...",
 "Установленные": "Installed",
 "Установлено": "Installed",
 "Установлено ✓": "Installed ✓",
 "Фаза 1/3: Стресс-тест CPU (100%)...": "Phase 1/3: CPU stress test (100%)...",
 "Фаза 2/3: ОЗУ и Frametime Jitter...": "Phase 2/3: RAM and frametime jitter...",
 "Фаза 3/3: Запись/чтение SSD 1 GB...": "Phase 3/3: SSD write/read 1 GB...",
 "Фиксы": "Fixes",
 "Чистый перезапуск ядра при включении ПК без накопившихся багов.": "Clean kernel restart on power-on, free of accumulated bugs.",
 "Ядро в ОЗУ (DisablePagingExecutive)": "Kernel in RAM (DisablePagingExecutive)",
 "Ожидание...": "Waiting...",
 "Работает": "Running",
 "Выкл": "Off",
 "Выключено": "Disabled",
 "Отключено": "Disabled",
 "Присутствует": "Present",
 "Неизвестно": "Unknown",
 "Не поддерживается": "Not supported",
 "BSOD дампы": "BSOD dumps",
 "Аварийные дампы памяти Windows": "Windows crash memory dumps",
 "Временные файлы": "Temporary files",
 "Временные файлы Windows": "Windows temporary files",
 "Временные файлы текущего пользователя": "Current user's temporary files",
 "Кэш видеодрайверов": "Video driver cache",
 "Кэш ускорения запуска Windows": "Windows startup acceleration cache",
 "Кэш шейдеров DirectX": "DirectX shader cache",
 "Системный каталог C:\\Windows\\Temp": "System folder C:\\Windows\\Temp",
 "Winget не найден в системе. Установите «Установщик приложений» из Microsoft Store.": "Winget was not found. Install “App Installer” from the Microsoft Store.",
 "Команда удаления не подтверждена в реестре Windows.": "The uninstall command was not confirmed in the Windows registry.",
 "Не удалось подключиться к серверу активации. Проверьте интернет.": "Could not connect to the activation server. Check your internet connection.",
 "Неверный формат ключа. Используйте ключ вида UZI1-...": "Invalid key format. Use a key like UZI1-...",
 "Недопустимое имя исполняемого файла.": "Invalid executable file name.",
 "Недопустимое имя файла резервной копии.": "Invalid backup file name.",
 "Недопустимый идентификатор пакета": "Invalid package ID",
 "Недопустимый идентификатор устройства.": "Invalid device ID.",
 "Неизвестный тариф ключа.": "Unknown key plan.",
 "Нет прав администратора! Запустите Uzi.exe от имени администратора.": "Administrator rights required! Run Uzi.exe as administrator.",
 "Повреждённый или неверный лицензионный ключ.": "Corrupted or invalid license key.",
 "Подпись лицензионного ключа недействительна.": "The license key signature is invalid.",
 "Строка удаления не найдена": "Uninstall string not found",
 "включён": "enabled",
 "выключен": "disabled"
};
  const CY = /[А-Яа-яЁё]/;
  const norm = s => s.replace(/\s+/g, ' ').trim();
  const SKIP = { SCRIPT: 1, STYLE: 1, TEXTAREA: 1 };

  const PATTERNS = [
    [/^Тариф: (.+)$/, m => 'Plan: ' + m[1]],
    [/^Тариф (\S+) доступен ✓$/, m => 'Plan ' + m[1] + ' unlocked ✓'],
    [/^Требуется подписка Uzi (\S+) для этого действия\.$/, m => 'Uzi ' + m[1] + ' subscription required for this action.'],
    [/^Требуется подписка Uzi (\S+)$/, m => 'Uzi ' + m[1] + ' subscription required'],
    [/^Требуется подписка (\S+)$/, m => m[1] + ' subscription required'],
    [/^Подписка Uzi (\S+)$/, m => 'Uzi ' + m[1] + ' subscription'],
    [/^Подписка активирована: (.+)$/, m => 'Subscription activated: ' + m[1]],
    [/^До (\S+) \(осталось (\d+) дн\.\)$/, m => 'Until ' + m[1] + ' (' + m[2] + ' days left)'],
    [/^Потоков: (\S+) \| Выбрано: (\S+)$/, m => 'Threads: ' + m[1] + ' | Selected: ' + m[2]],
    [/^(.*) Потоков$/, m => m[1] + ' Threads'],
    [/^Ядро #(.*)$/, m => 'Core #' + m[1]],
    [/^Профиль ядер сохранён: (.*)$/, m => 'Core profile saved: ' + m[1]],
    [/^Пресет: (.*)$/, m => 'Preset: ' + m[1]],
    [/^Запуск Winget: (.*)$/, m => 'Starting Winget: ' + m[1]],
    [/^Ошибка: (.*)$/, m => 'Error: ' + m[1]],
    [/^Установлено: (.*)$/, m => 'Installed: ' + m[1]],
    [/^Запись (\S+)%$/, m => 'Write ' + m[1] + '%'],
    [/^Запущено удаление: (.*)$/, m => 'Uninstall started: ' + m[1]],
    [/^Пакет (.*) не найден в Winget$/, m => 'Package ' + m[1] + ' not found in Winget'],
    [/^Пресет (.*) \((.*)\) применён(.*)$/, m => 'Preset ' + m[1] + ' (' + m[2] + ') applied' + m[3]],
    [/^Слишком много неверных попыток\. Подождите (\d+) сек\.$/, m => 'Too many failed attempts. Wait ' + m[1] + ' s.'],
    [/^Твик '(.*)' (включён|выключен) \(рекомендуется перезагрузка\)\.$/, m => "Tweak '" + m[1] + "' " + (m[2] === 'включён' ? 'enabled' : 'disabled') + ' (restart recommended).'],
    [/^Ускорение \[(.*)\]: применено модулей — (\d+)\.$/, m => 'Boost [' + m[1] + ']: modules applied — ' + m[2] + '.']
  ];

  function tr(text) {
    const t = norm(text);
    if (!CY.test(t)) return null;
    if (Object.prototype.hasOwnProperty.call(DICT, t)) return DICT[t];
    for (let i = 0; i < PATTERNS.length; i++) {
      const m = t.match(PATTERNS[i][0]);
      if (m) return PATTERNS[i][1](m);
    }
    // leading symbols such as "● Выключено" or "✓ Готово"
    const sym = t.match(/^([^A-Za-zА-Яа-я0-9(]+\s)(.+)$/);
    if (sym && CY.test(sym[2])) {
      const q = tr(sym[2]);
      if (q !== null) return sym[1] + q;
    }
    // compound lines such as "a • b" or "a | b"
    const parts = t.split(/( • | \| )/);
    if (parts.length > 1) {
      const out = parts.map(p => {
        if (p === ' • ' || p === ' | ') return p;
        if (!CY.test(p)) return p;
        const q = Object.prototype.hasOwnProperty.call(DICT, p.trim()) ? DICT[p.trim()] : null;
        return q === null ? p : q;
      }).join('');
      if (!CY.test(out)) return out;
    }
    return null;
  }

  let mode = 'ru';
  const origText = new WeakMap();
  const origAttr = new WeakMap();
  const ATTRS = ['placeholder', 'title', 'alt'];

  function xText(n) {
    const raw = n.nodeValue;
    if (!raw || !CY.test(raw)) return;
    const p = n.parentNode;
    if (p && SKIP[p.nodeName]) return;
    const t = tr(raw);
    if (t === null) return;
    origText.set(n, raw);
    n.nodeValue = raw.match(/^\s*/)[0] + t + raw.match(/\s*$/)[0];
  }
  function xAttr(el, a) {
    const v = el.getAttribute(a);
    if (!v || !CY.test(v)) return;
    const t = tr(v);
    if (t === null) return;
    let o = origAttr.get(el); if (!o) { o = {}; origAttr.set(el, o); }
    o[a] = v;
    el.setAttribute(a, t);
  }
  function walk(root) {
    if (root.nodeType === 3) { xText(root); return; }
    if (root.nodeType !== 1 || SKIP[root.nodeName]) return;
    ATTRS.forEach(a => { if (root.hasAttribute && root.hasAttribute(a)) xAttr(root, a); });
    const tw = document.createTreeWalker(root, NodeFilter.SHOW_TEXT | NodeFilter.SHOW_ELEMENT, null);
    let n;
    while ((n = tw.nextNode())) {
      if (n.nodeType === 3) xText(n);
      else if (!SKIP[n.nodeName]) ATTRS.forEach(a => { if (n.hasAttribute(a)) xAttr(n, a); });
    }
  }
  function restore() {
    const tw = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT | NodeFilter.SHOW_ELEMENT, null);
    let n;
    while ((n = tw.nextNode())) {
      if (n.nodeType === 3) {
        if (origText.has(n)) { n.nodeValue = origText.get(n); origText.delete(n); }
      } else if (origAttr.has(n)) {
        const o = origAttr.get(n);
        Object.keys(o).forEach(a => n.setAttribute(a, o[a]));
        origAttr.delete(n);
      }
    }
  }

  const mo = new MutationObserver(list => {
    if (mode !== 'en') return;
    for (const r of list) {
      if (r.type === 'childList') r.addedNodes.forEach(walk);
      else if (r.type === 'characterData') xText(r.target);
      else if (r.type === 'attributes') xAttr(r.target, r.attributeName);
    }
  });
  function start() {
    mo.observe(document.body, { childList: true, subtree: true, characterData: true, attributes: true, attributeFilter: ATTRS });
  }
  if (document.body) start(); else document.addEventListener('DOMContentLoaded', start);

  // native dialogs
  ['alert', 'confirm'].forEach(k => {
    const f = window[k];
    window[k] = function (msg) { return f.call(window, mode === 'en' && typeof msg === 'string' ? (tr(msg) || msg) : msg); };
  });

  window.uziI18n = {
    apply(l) {
      mode = l === 'en' ? 'en' : 'ru';
      if (mode === 'en') walk(document.body); else restore();
    },
    tr(s) { return mode === 'en' ? (tr(s) || s) : s; },
    // returns remaining untranslated Cyrillic strings (for QA)
    leftovers() {
      const out = new Set();
      const tw = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT, null);
      let n; while ((n = tw.nextNode())) { if (CY.test(n.nodeValue) && !SKIP[n.parentNode.nodeName]) out.add(norm(n.nodeValue)); }
      document.querySelectorAll('[placeholder],[title],[alt]').forEach(e => ATTRS.forEach(a => { const v = e.getAttribute(a); if (v && CY.test(v)) out.add('@' + a + ':' + v); }));
      return Array.from(out);
    }
  };
})();
