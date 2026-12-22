# atari-800xl

The Atari 8-bit XL/XE family: shared 800XL wiring, the 800XL and 130XE boards in NTSC and PAL, and the headless runtime.

| Crate | Registry |
|---|---|
| [`emu198x-common-atari-800xl`](crates/emu198x-common-atari-800xl) | [crates.io](https://crates.io/crates/emu198x-common-atari-800xl) |
| [`emu198x-machine-atari-800xl`](crates/emu198x-machine-atari-800xl) | [crates.io](https://crates.io/crates/emu198x-machine-atari-800xl) |
| [`emu198x-machine-atari-800xl-pal`](crates/emu198x-machine-atari-800xl-pal) | [crates.io](https://crates.io/crates/emu198x-machine-atari-800xl-pal) |
| [`emu198x-machine-atari-130xe-ntsc`](crates/emu198x-machine-atari-130xe-ntsc) | [crates.io](https://crates.io/crates/emu198x-machine-atari-130xe-ntsc) |
| [`emu198x-machine-atari-130xe-pal`](crates/emu198x-machine-atari-130xe-pal) | [crates.io](https://crates.io/crates/emu198x-machine-atari-130xe-pal) |
| [`emu198x-runtime-atari-800xl`](crates/emu198x-runtime-atari-800xl) | [crates.io](https://crates.io/crates/emu198x-runtime-atari-800xl) |

Part of [Emu198x](https://github.com/emu198x/emu198x), a family of
cycle-accurate retro-computing emulators. Used by the Emu198x Atari 800XL binary and the browser fleet.

The runtime recognises the ROMs in MAME's `a800xl` and `a130xe` sets by
checksum, so it finds them in the ROM directory as zips or loose files under any
name.

Each crate is versioned on its own and bumps only when it changes. Releases go
through release-plz: merging its release pull request tags the crate and
publishes it.

Licensed GPL-2.0-or-later.
