# ESP32-S3 + Rust — Aprendiendo embedded

Proyectos pequeños para aprender a programar el ESP32-S3 con Rust desde cero.
Cada carpeta es un experimento independiente con un objetivo concreto.

## Proyectos

| Proyecto | Descripción |
|---|---|
| `led` | Parpadeo de un LED (el "Hola mundo" del hardware) |
| `button` | Leer el estado de un pulsador y reaccionar |
| `potenciometro` | Leer un valor analógico con el ADC |

## Stack

- **Lenguaje:** Rust
- **Hardware:** ESP32-S3
- **HAL:** [esp-hal](https://github.com/esp-rs/esp-hal)
- **Toolchain:** `esp` (Xtensa)
- **Flash:** `espflash`

## Requisitos

### 1. Driver USB

Instalar el driver CH343 para que el Mac reconozca el chip.
Una vez instalado, comprueba que aparece el dispositivo:

```bash
ls /dev/cu.wchusbserial*
```

### 2. Herramientas de Rust

```bash
# Toolchain de Xtensa para ESP32
cargo install espup
espup install

# Herramientas de flash y generación de proyectos
cargo install espflash cargo-espflash
cargo install esp-generate
```

### 3. Crear un proyecto nuevo

```bash
esp-generate --chip esp32s3 nombre_proyecto
```

> **Importante:** después de crearlo, añade el proyecto a
> `.vscode/settings.json` en la raíz, dentro de `rust-analyzer.linkedProjects`:
>
> ```json
> "rust-analyzer.linkedProjects": [
>     "button/Cargo.toml",
>     "led/Cargo.toml",
>     "potenciometro/Cargo.toml",
>     "nombre_proyecto/Cargo.toml"
> ]
> ```
>
> Luego reinicia rust-analyzer:
> `Cmd+Shift+P` → "rust-analyzer: Restart server"

## Uso

Cada proyecto se compila y flashea de forma independiente:

```bash
cd led
cargo espflash flash --monitor
```

## Progreso

Este repo está en construcción activa. El objetivo es ir añadiendo proyectos a medida que aprendo más sobre embedded y Rust.
