<div align="center">

![SoundX Router Banner](../../static/logo1.png)

**La herramienta de estudio para enrutamiento y mezcla de audio multi-aplicación en Windows.**

[![Version](https://img.shields.io/badge/Version-V1.0.5-blueviolet)](https://github.com/eYushaa/SoundXRouter/releases/latest)
[![Rust](https://img.shields.io/badge/Rust-stable-orange.svg)](https://www.rust-lang.org/)
[![Platform](https://img.shields.io/badge/Platform-Windows-0078D6.svg)](https://www.microsoft.com/windows)
[![License](https://img.shields.io/badge/License-MIT-green.svg)](https://github.com/eYushaa/SoundXRouter)

**Idiomas:**
[English](../../README.md) ·
[Türkçe](README.tr.md) ·
[العربية](README.ar.md) ·
[Русский](README.ru.md) ·
[简体中文](README.zh.md) ·
[日本語](README.ja.md) ·
[עברית](README.he.md) ·
[Français](README.fr.md) ·
[Deutsch](README.de.md) ·
**Español**

</div>

---

## Novedades de la V1.0.5 (Changelog)

- **Reescrito en Rust:** SoundX Router es ahora un único ejecutable nativo de unos 4 MB en lugar de 135 MB, sin Python ni servidor web local.
- **Motor de audio WASAPI nativo:** Un solo controlador de baja latencia sustituye la elección MME / DirectSound / WDM-KS, Windows convierte las frecuencias automáticamente y los dispositivos se recuerdan por su ID de Windows.
- **Tus ajustes se conservan:** `config.json`, `presets.json`, `keybinds.json` y la carpeta `sounds/` siguen funcionando; las selecciones antiguas de controlador y dispositivos se convierten en el primer inicio.

---

## Novedades de la V1.0.4 (Changelog)

- **Guía animada de bienvenida:** Tutorial interactivo de 6 pasos que se abre automáticamente al primer inicio en el idioma de Windows (los 10 idiomas incluidos) y puede abrirse en cualquier momento desde el botón **`?`**. Explica entrada/salida virtual, monitoreo en auriculares, mezclador de aplicaciones y Soundboard/atajos.
- **Configuración interactiva y prueba inmediata en la guía:** Elige controlador de audio, micrófono de entrada, salida virtual Master y monitoreo en auriculares (interruptor, dispositivo y volumen) directamente dentro del tutorial, con alerta en vivo de bucle de eco, botón **Enviar tono de prueba** y prueba **Probar enrutamiento ahora**.
- **Indicación dinámica del micrófono de salida en el paso final:** Muestra el nombre exacto del micrófono de salida configurado con copia en un clic y explica cómo seleccionarlo como entrada de audio en la Grabadora de voz, Discord, OBS u otras apps.
- **Instalador integrado de VB-Cable y detección en vivo:** Si falta VB-Audio Virtual Cable, descarga e inicia el instalador oficial y detecta automáticamente cuando finaliza sin reiniciar la aplicación.
- **Aplicación en caliente en tiempo real y correcciones visuales:** Cambiar el controlador, los dispositivos de entrada/salida, el dispositivo de monitoreo, el ambiente del Soundboard o un preajuste mientras el enrutamiento está activo ahora se aplica al instante sin reiniciar; también corrige el centrado modal, el osciloscopio a ancho completo y los espaciados en QtWebEngine Chromium 83.

---

## Novedades de la V1.0.3 (Changelog)

- **8 Temas de Estudio:** Selector integrado con **Liquid Glass**, **Midnight Indigo**, **Blanco Día (Light)**, **Negro Puro AMOLED**, **Cyberpunk Neon**, **Bosque Esmeralda**, **Atardecer** y **Nórdico Ártico**, con contraste calibrado y paletas de osciloscopio a juego.
- **10 Idiomas y Detección Automática:** Traducción completa en **English, Türkçe, العربية, Русский, 简体中文, 日本語, עברית, Français, Deutsch y Español**. Al iniciar por primera vez, detecta automáticamente el idioma de Windows (o usa inglés por defecto) y permite cambiarlo desde la barra superior.
- **Renovación Total con Iconos SVG Vectoriales:** Sustitución de todos los emojis por iconos SVG nítidos adaptados al tema en pestañas, tarjetas de aplicaciones, controles de silencio, alertas y botones del Soundboard.
- **Tipografía por Escritura y Soporte RTL Completo:** Fuentes dedicadas (`Plus Jakarta Sans`, `Inter`, `Cairo`, `Rubik`, `Noto Sans SC`, `Noto Sans JP`), escalado de fuente fuera del japonés para mejorar la legibilidad, diseño espejo de derecha a izquierda (`RTL`) para árabe y hebreo, y corrección BiDi de paréntesis en listas de dispositivos.
- **Encabezado Centrado y Ajustes Visuales:** Cuadrícula simétrica de 3 columnas (`1fr auto 1fr`) que mantiene centradas las pestañas (`0px` de desplazamiento) al activar el enrutamiento, eliminación de bordes oscuros en esquinas redondeadas, botón inferior compacto **INICIAR / DETENER** alineado al osciloscopio y polyfill `flex-gap` para QtWebEngine Chromium 83.

---

## Capturas de pantalla

> Capturas tomadas sobre la interfaz en inglés de la versión V1.0.3.

| Mezclador de Audio por App | Enrutamiento y Dispositivos |
| :---: | :---: |
| ![Application Audio Mixer](../screenshots/app-mixer.png) | ![Routing and Devices](../screenshots/routing-devices.png) |

| Soundboard Integrado | Temas Blanco Día y Negro Puro AMOLED |
| :---: | :---: |
| ![Soundboard](../screenshots/soundboard.png) | ![Daylight White Theme](../screenshots/theme-light.png) |

<div align="center">

![Pure Black AMOLED Theme](../screenshots/theme-amoled.png)

</div>

---

## ¿Qué es SoundX Router?

**SoundX Router** es tu laboratorio de alquimia sonora para Windows. Olvídate de transmitir un micrófono seco y solitario: fusiona tu voz en tiempo real con música, audio de juegos, pestañas del navegador, atmósferas ambientales y efectos de tu soundboard en una mezcla única, y enruta ese cóctel sonoro directamente hacia Discord, OBS Studio, tus partidas o la Grabadora de voz.

### Capacidades principales

1. **Mezclador Multi-Aplicación en Tiempo Real:** Captura y mezcla audio de varios programas simultáneamente en tu canal de micrófono con deslizadores (`0–150%`), botón de silencio y medidores VU por aplicación.
2. **Puente de Micrófono Virtual:** Envía la mezcla final a **SteelSeries Sonar - Microphone**, **VB-Audio Virtual Cable** o cualquier controlador virtual.
3. **Copia en 1 Clic y Tono de Prueba:** Copia el nombre del dispositivo de salida o envía un tono de prueba para verificar los niveles en Discord u OBS.
4. **Protección contra Bucles de Retroalimentación:** Detecta automáticamente si el mismo cable virtual se selecciona en entrada y salida para evitar ecos.
5. **Monitoreo Inteligente en Auriculares (Smart Preview):** Escucha exactamente lo que transmites en tus auriculares reales sin retroalimentación en el micrófono.
6. **Medidores VU y Osciloscopio en Vivo:** Monitorización continua de **Entrada Mic**, **Mezcla Apps** y **Salida Master**.
7. **Preajustes y Guardado Automático:** Guarda perfiles completos en `presets.json`; aplicaciones activas, volúmenes, tema e idioma se conservan en `config.json`.
8. **Soundboard Integrado:** Reproduce bucles ambientales y efectos desde `sounds/` mediante atajos globales (`keybinds.json`) incluso en juegos a pantalla completa.

---

## Instalación

Puedes instalar SoundX Router fácilmente descargando y ejecutando `SoundXRouter-Setup.exe` desde la página de [Releases](https://github.com/eYushaa/SoundXRouter/releases).

---

## Configuración Recomendada para Discord / OBS

| Ajuste en SoundX Router | Selección en SoundX Router | Entrada de Micrófono en Discord / OBS |
| --- | --- | --- |
| **Micrófono / Entrada principal** | Micrófono USB o `CABLE Output (VB-Audio Virtual Cable)` | — |
| **Salida virtual Master** | `SteelSeries Sonar - Microphone` o `CABLE Input` | Elige el dispositivo correspondiente (`CABLE Output` o `SteelSeries Sonar`) |
| **Monitoreo en Auriculares** | Tus auriculares o altavoces físicos | Selecciona tus auriculares reales como salida |

---

## Estructura del Proyecto

```text
SoundXRouter/
├── src/main.rs             # Ventana WebView2 sin bordes
├── src/api.rs              # API local de la interfaz
├── src/manager.rs          # Detección de dispositivos, enrutamiento y preajustes
├── src/engine.rs           # Motor de mezcla y baja latencia con WASAPI
├── src/app_mixer.rs        # Captura WASAPI por proceso
├── src/devices.rs          # Utilidades del registro y dispositivos de Windows
├── src/hotkeys.rs          # Gestor de atajos globales del Soundboard
├── Cargo.toml              # Dependencias de Rust (cargo build --release)
├── templates/index.html    # Plantilla HTML principal de la interfaz
├── static/                 # Módulos CSS, temas, i18n, polyfill flex-gap, JS y logo.ico
└── docs/                   # READMEs en 10 idiomas y capturas de pantalla
```

---

<div align="center">

**Desarrollado con dedicación por eYushaa**  
*Controla tu sonido, domina tu directo.*

</div>
