//! The published dumps of the Atari 800XL and 130XE firmware, by chip, size and
//! SHA-1.
//!
//! The names and checksums are those of MAME's ROM sets `a800xl` and `a130xe`.
//! `emu198x-shell` finds a chip by them whatever its file is called, on its own
//! or in a set's zip.

use emu198x_shell::{DumpPart, KnownFirmware};

use crate::profiles::{BASIC_FIRMWARE_ID, Model, OS_FIRMWARE_ID};

/// BASIC revision C first, then revision B.
const KNOWN: &[KnownFirmware] = &[
    KnownFirmware::new(
        OS_FIRMWARE_ID,
        &[DumpPart::whole(
            "co61598b.rom",
            0x4000,
            "ae4f523ba08b6fd59f3cae515a2b2410bbd98f55",
        )],
    ),
    KnownFirmware::new(
        BASIC_FIRMWARE_ID,
        &[DumpPart::whole(
            "co24947a.rom",
            0x2000,
            "3693c9cb9bf3b41bae1150f7a8264992468fc8c0",
        )],
    ),
    KnownFirmware::new(
        BASIC_FIRMWARE_ID,
        &[DumpPart::whole(
            "co60302a.rom",
            0x2000,
            "7ad88dd99ff4a6ee66f6d162074db6f8bef7a9b6",
        )],
    ),
];

pub(crate) const fn known_firmware(model: Model) -> &'static [KnownFirmware] {
    match model {
        Model::A800xlNtsc | Model::A800xlPal | Model::A130xeNtsc | Model::A130xePal => KNOWN,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_dump_is_for_an_image_its_model_takes() {
        for model in Model::ALL {
            let sources = model.firmware_sources();
            for entry in known_firmware(model) {
                assert!(
                    sources.iter().any(|source| source.id == entry.id),
                    "{model:?}: {}",
                    entry.id
                );
                assert_eq!(
                    entry.image_size(),
                    if entry.id == OS_FIRMWARE_ID {
                        0x4000
                    } else {
                        0x2000
                    },
                    "{model:?}: {}",
                    entry.id
                );
                for part in entry.parts {
                    assert!(part.offset + part.length <= part.size, "{}", part.chip);
                    assert_eq!(part.sha1.len(), 40, "{}", part.chip);
                }
            }
        }
    }
}
