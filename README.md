# Hope Windows Toolkit 0.1.0

[Download / Скачать Windows x64](https://github.com/ProstoDaniil/Hope-Windows-Toolkit/releases/tag/v0.1.0) · [Русский](#русский) · [English](#english)

**Портативная утилита настройки и диагностики Windows 11 x64 на Rust.**  
Никаких Python, .NET, WebView, установщика или фоновой службы. Скачайте архив выпуска, распакуйте и запускайте `HopeWindowsToolkit.exe` (в исходниках готовая локальная сборка находится в `dist/`). Бесплатный исходный код GPLv3.


## Скриншоты / Screenshots

Снимки нативного интерфейса 0.1.0 с демонстрационными показателями, без применения настроек. / Native 0.1.0 UI captured with demo data; no system changes applied.

| Главная / Home | Приватность / Privacy |
| --- | --- |
| ![Главная](docs/screenshot-home.png) | ![Приватность](docs/screenshot-privacy.png) |
| **Электропитание / Power** | **Расширенные / Advanced** |
| ![Электропитание](docs/screenshot-power.png) | ![Расширенные](docs/screenshot-advanced.png) |
## Русский

### Как пользоваться
1. Запустите EXE обычным двойным щелчком. На главной показан рекомендуемый набор, CPU, память, свободное место и время работы.
2. Выберите раздел: Приватность, Система, Игры, Сеть, Электропитание. Нажмите на строку, прочитайте объяснение, добавьте только нужное в план. **НАСТРОЕНО** означает совпадение записанного значения, не гарантирует, что драйвер или групповая политика применяет его. Никаких автоматических записей.
3. «Готовые наборы» выбирает рекомендуемый, игровой без захвата, десктоп OLED или батарейный профиль. Это только план. Можно просмотреть, изменить и очистить его.
4. HKLM, BCD и параметры питания требуют администратора; поднимите права штатной кнопкой UAC и выберите нужные пункты снова. Для личного компьютера; не используйте для обхода политики организации.
5. Нажмите «Посмотреть план» и «Применить». Конфликтующие значения исключаются. Сначала сохраняется предыдущее значение, затем производится запись. При сбое пакет останавливается; журнал доступен для отката.
6. «Откат» восстанавливает предыдущий пакет в обратном порядке. Если значение изменено другим ПО, откат старается его не перезаписывать. При необходимости повторный откат доступен. Журналы: `%LOCALAPPDATA%\HopeWindowsToolkit\rollback`. Не удаляйте их, пока хотите иметь возможность отката.
7. Диагностика: сведения о Windows, CPU/GPU, VRAM при доступных счётчиках, SSD, свободное место, TRIM, Defender, firewall, Ethernet/Wi-Fi и текущая схема питания; SFC/DISM/CHKDSK только проверяют, не ремонтируют. Локальный тест сети и дисковых счётчиков не создаёт тестовых файлов. Внешний Ping 1.1.1.1 запускается только по отдельному подтверждению.
8. Меню «Хранилище» анализирует пользовательские кэши и .tmp старше семи суток. Очистка после явного подтверждения только в обычном режиме без повышения прав, не восстанавливается. Windows Storage Sense и штатная оптимизация дисков запускаются отдельно. Никакие пользовательские документы/игры/префетч не удаляются. После очистки шейдеров первое время возможны рывки.

### Ограничения
- Не отключаем Defender, брандмауэр, Secure Boot, контроль драйверов, VBS/Memory Integrity, UAC, Windows Update.
- Windows Home/Pro: полное отключение всей телеметрии не поддерживается. Понижаем объём необязательной диагностики; не повышаем существующий 0. Рекламный ID и подсказки не равны блокировщику рекламы. Политики и версии Windows могут игнорировать параметры.
- HAGS, MMCSS, per-NIC TCP ACK/TCPNoDelay, сон сетевого адаптера и BCD находятся в дополнительных настройках. Не обещают прироста FPS/снижения пинга; проверяйте до/после. NIC ограничены активными физическими IPv4-адаптерами, виртуальные VPN не изменяются. Изменения BCD требуют отдельного предупреждения, проверки полностью расшифрованного диска и ручной перезагрузки. Перед BCD сделайте полный бэкап, проверьте среду восстановления; если статус BitLocker неизвестен, операция блокируется. 
- Отдельные изменения могут требовать перезагрузки, входа снова или быть недоступны на устройстве. Гибернационный файл при восстановлении заново создаётся через powercfg; Windows может выбрать поддерживаемый размер. Созданная схема Hope Ultimate сохраняется при откате активной схемы.
- Откат не заменяет образ системы. Любой сторонний твик-тул может переопределить изменения. Очистка не имеет отката.
- EXE не подписан. Не отключайте защиты и не обходите предупреждения ради запуска.
- Тестирование 0.1.0: Windows 11 x64; реальные чтения конфигурации, диагностика и анализ кэшей, unit-тесты реестра в изолированном тестовом ключе, проверка конфликтов и журнала; опасные изменения и операции администратора не применялись на рабочей системе.

### Полезные ссылки
- [WinRust](https://github.com/HuhDept/WinRust)
- [CompactGUI](https://github.com/IridiumIO/CompactGUI)
- [UniGetUI](https://github.com/Devolutions/UniGetUI)
- [Vulkanizer Pro](https://github.com/ProstoDaniil/Vulkanizer-Pro)
- Microsoft: [powercfg](https://learn.microsoft.com/en-us/windows-hardware/design/device-experiences/powercfg-command-line-options), [диагностика Windows](https://learn.microsoft.com/en-us/windows/configuration/configure-windows-diagnostic-data-in-your-organization), [Delivery Optimization](https://learn.microsoft.com/en-us/windows/deployment/do/waas-delivery-optimization-reference), [idle timeout](https://learn.microsoft.com/en-us/windows-hardware/customize/power-settings/disk-settings-disk-idle-timeout).

## English
Portable native Windows 11 x64 setup and diagnostics utility. No installer or automatic system modifications. Choose categories and add individual settings to an explicit plan; confirm application. Machine settings require administrator. Each prior value is journaled before writing and the last batch can be reverted; cleanup is explicitly irreversible. Experimental boot and networking tweaks are isolated, never part of recommended presets, and no FPS or latency gain is promised. Security protections and Windows Update are not disabled. BCD changes refuse encrypted/unknown system volumes. Download and extract the release ZIP, then run `HopeWindowsToolkit.exe`; build from source with `build.ps1` or `cargo build --release --locked` using Rust MSVC x64 and a Windows SDK. Original source licensed GPL-3.0-only; dependencies retain their respective licenses.

Read-only CLI for diagnostics/testing: `HopeWindowsToolkit.exe --report report.txt audit` (audit/status/latency/power/cleanup). The cleanup report only estimates candidates, not deletes them. Reports are local; redact personal system details before sharing.

