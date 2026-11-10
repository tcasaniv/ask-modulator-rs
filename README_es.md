# ask-modulator (Español)

[![Crates.io](https://img.shields.io/crates/v/ask-modulator.svg)](https://crates.io/crates/ask-modulator)
[![Documentation](https://docs.rs/ask-modulator/badge.svg)](https://docs.rs/ask-modulator)
[![Licencia: GPL-3.0](https://img.shields.io/badge/License-GPL--3.0-blue.svg)](LICENSE)

Modulador digital en banda base I/Q para Modulación por Desplazamiento de Amplitud (ASK) y manipulación todo/nada (OOK) en Rust para Radio Definida por Software (SDR).

## Características
- **Esquemas:** OOK binario (On-Off Keying), 2-ASK con nivel bajo configurable y 4-ASK multinivel (2 bits por símbolo).
- **Banda Base e IF:** Salida compleja analítica pura $(I, Q)$ o con desplazamiento de portadora IF.
- **Entradas:** Flujos directos de bits (`&[u8]`) o cadenas de bytes.
- **CLI:** Herramienta de línea de comandos `ask-cli`.
- **WebAssembly:** Soporte nativo para `wasm32-unknown-unknown`.

## Licencia
GPL-3.0-or-later. Desarrollado como parte de [Signals SDR](https://github.com/tcasaniv/signals-sdr).
