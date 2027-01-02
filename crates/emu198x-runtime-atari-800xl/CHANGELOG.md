# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.54.6](https://github.com/emu198x/atari-800xl/compare/emu198x-runtime-atari-800xl-v0.54.5...emu198x-runtime-atari-800xl-v0.54.6) - 2027-01-02

### Fixed

- type a long line into BASIC without losing the next one

## [0.54.5](https://github.com/emu198x/atari-800xl/compare/emu198x-runtime-atari-800xl-v0.54.4...emu198x-runtime-atari-800xl-v0.54.5) - 2027-01-02

### Fixed

- refuse characters the Atari 800XL has no key for

## [0.54.4](https://github.com/emu198x/atari-800xl/compare/emu198x-runtime-atari-800xl-v0.54.3...emu198x-runtime-atari-800xl-v0.54.4) - 2027-01-02

### Added

- play two-player and paddle games on the 800XL and 130XE

### Fixed

- *(atari-800xl)* play POKEY's short noise and read paddles as the chip does

## [0.54.3](https://github.com/emu198x/atari-800xl/compare/emu198x-runtime-atari-800xl-v0.54.2...emu198x-runtime-atari-800xl-v0.54.3) - 2026-12-31

### Dependencies

- updated the following local packages: emu198x-common-atari-800xl, emu198x-machine-atari-130xe-ntsc, emu198x-machine-atari-130xe-pal, emu198x-machine-atari-800xl, emu198x-machine-atari-800xl-pal

## [0.54.2](https://github.com/emu198x/atari-800xl/compare/emu198x-runtime-atari-800xl-v0.54.1...emu198x-runtime-atari-800xl-v0.54.2) - 2026-12-30

### Performance

- run the Atari 800XL with 4% less processor time

## [0.54.1](https://github.com/emu198x/atari-800xl/compare/emu198x-runtime-atari-800xl-v0.54.0...emu198x-runtime-atari-800xl-v0.54.1) - 2026-12-29

### Performance

- run the Atari 800XL with half the processor time

## [0.54.0](https://github.com/emu198x/atari-800xl/compare/emu198x-runtime-atari-800xl-v0.53.4...emu198x-runtime-atari-800xl-v0.54.0) - 2026-12-22

### Added

- [**breaking**] recognise ROMs by checksum and move to shell 0.45

## [0.53.4](https://github.com/emu198x/atari-800xl/compare/emu198x-runtime-atari-800xl-v0.53.3...emu198x-runtime-atari-800xl-v0.53.4) - 2026-12-12

### Added

- expose CPU bus activity for deterministic replay

### Changed

- First release under the `emu198x-runtime-atari-800xl` name. Until now the crate was
  `runtime-atari-800xl`, versioned with the Emu198x suite and unpublished.

### Added

- XEX program media with ordered segment loading and INIT/RUN execution

## [0.2.0](https://github.com/emu198x/emu198x/releases/tag/runtime-atari-800xl-v0.2.0) - 2026-06-04

### Added

- 6502 group on the shared debug tools (8 machines + Atari 800XL)
- Atari 800XL keyboard input
- *(parity)* Atari 5200 / 7800 / 800XL operational parity

### Other

- *(release)* independent per-machine versioning, baseline 0.2.0
- rustfmt the workspace clean
