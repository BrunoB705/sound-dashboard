# Sound Dashboard

Aplicación de escritorio nativa en **Rust** (`eframe`/`egui` + Windows Core Audio) para gestionar y automatizar el volumen y enrutamiento de audio en Windows 11, con mínimo consumo de RAM y CPU.

## Características

- **Control maestro independiente** para tus dos salidas principales (**Parlantes** / **Auriculares**) con perillas rotatorias (arrastre vertical, rueda del mouse, doble clic para 100%), botones `−` / `+` de a `5%`, mute y botón para cambiar el dispositivo predeterminado en 1 clic.
- **Sección MASTER contraíble** (`‹` / `›`) para liberar todo el ancho para las aplicaciones cuando lo necesites.
- **Mezclador por aplicación** con scroll horizontal, perillas rotatorias, `−` / `+` (`5%`), mute y botones de salida directos **`D | P | A`** (Predeterminado / Parlantes / Auriculares).
- **Reordenamiento Drag & Drop** (`⋮⋮`), fijar favoritas (`★`), buscador, modo **`Compacto`** y filtro **`Solo con audio`**.
- **Perfiles 1-clic** (*Música + Discord*, *Todo Auriculares*, *Solo Parlantes*) editables y personalizables desde la UI.
- **Atajos de teclado globales** (`RegisterHotKey`) para subir, bajar o mutear parlantes/auriculares y cambiar de perfil sin importar qué ventana tenga el foco.
- **Bandeja del sistema nativa** (`Shell_NotifyIconW`) y **eventos push COM** (`IMMNotificationClient`, `IAudioEndpointVolumeCallback`) para **0% CPU en reposo**.
- **Configuración en JSON** (`%APPDATA%\SoundDashboard\config.json`), 100% editable desde la interfaz.

## Capturas

![Vista principal](docs/screenshots/consola.png)

![Modo Mini](docs/screenshots/mini.png)

## Requisitos

- Windows 10 / 11
- Rust (`cargo` y `rustc`)

## Compilar y ejecutar

```powershell
# Verificación rápida
cargo check

# Compilar versión optimizada (un solo .exe liviano sin consola)
cargo build --release
```

El ejecutable final queda en:
`target\release\sound-dashboard.exe`

## Configuración desde la UI

- **Alias de dispositivos:** en **Ajustes**, elegí tus salidas detectadas en Windows para mapear los alias `P` (*Parlantes*) y `A` (*Auriculares*).
- **Perfiles:** en **Perfiles**, creá o editá presets indicando dispositivo predeterminado y reglas por `.exe` (ej. `chrome.exe` → Parlantes, `discord.exe` → Auriculares).
- **Atajos globales:** en **Ajustes → Atajos de teclado globales**, activá/desactivá y elegí la combinación deseada. Por defecto:
  - `Ctrl + Alt + ↑` / `↓` / `M`: subir / bajar / mutear **Parlantes**
  - `Ctrl + Alt + Shift + 1` / `2` / `3`: aplicar los primeros 3 perfiles
- **Bandeja del sistema:** al cerrar (`X`) o pulsar `—`, la app se minimiza y sigue atendiendo hotkeys desde la bandeja. Hacé clic en el ícono del tray para reabrirla, o clic derecho para cambiar de perfil o elegir **Salir**.

## Estructura del proyecto

```text
src/
├── main.rs            # Inicialización COM y ventana eframe (glow)
├── app.rs             # Estado global, eventos push y acciones
├── audio/
│   ├── devices.rs     # Dispositivos de salida y volumen maestro
│   ├── sessions.rs    # Sesiones de audio por app (.exe)
│   ├── routing.rs     # IPolicyConfig (default) + AudioPolicyConfig (per-app Win 11)
│   ├── events.rs      # Callbacks COM push (0% CPU en reposo)
│   └── types.rs       # Structs y errores tipados
├── config/            # Persistencia atómica en config.json (serde_json)
├── os/                # Único hilo Win32: RegisterHotKey + Shell_NotifyIconW
└── ui/                # Audio Console con knobs, perfiles y ajustes
```
