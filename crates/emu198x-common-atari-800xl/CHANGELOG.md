# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.53.7](https://github.com/emu198x/atari-800xl/compare/emu198x-common-atari-800xl-v0.53.6...emu198x-common-atari-800xl-v0.53.7) - 2027-01-02

### Added

- read both controller jacks and four paddles on the XL and XE boards

### Fixed

- *(atari-800xl)* play POKEY's short noise and read paddles as the chip does

## [0.53.6](https://github.com/emu198x/atari-800xl/compare/emu198x-common-atari-800xl-v0.53.5...emu198x-common-atari-800xl-v0.53.6) - 2026-12-31

### Fixed

- stop memory growing while an Atari 800XL plays

## [0.53.5](https://github.com/emu198x/atari-800xl/compare/emu198x-common-atari-800xl-v0.53.4...emu198x-common-atari-800xl-v0.53.5) - 2026-12-29

### Performance

- run the Atari 800XL with half the processor time

## [0.53.4](https://github.com/emu198x/atari-800xl/compare/emu198x-common-atari-800xl-v0.53.3...emu198x-common-atari-800xl-v0.53.4) - 2026-12-12

### Added

- expose CPU bus activity for deterministic replay

### Fixed

- preserve unwind safety when tracing CPU bus activity

### Changed

- First release under the `emu198x-common-atari-800xl` name. Until now the crate was
  `common-atari-800xl`, versioned with the Emu198x suite and unpublished.
