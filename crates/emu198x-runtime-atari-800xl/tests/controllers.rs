//! Host input events for both controller jacks, as a program reads them.
//!
//! The cartridge is this project's own, so no ROM is needed. It reads the
//! hardware directly: the joysticks and paddle buttons on PIA port A, the fire
//! buttons on the GTIA triggers, and the paddles from POKEY once ALLPOT says a
//! scan has finished. Where each control belongs is from "Mapping the Atari"
//! (Ian Chadwick, 1985): PORTA, PTRIG0, TRIG0 and PADDL0.

use emu198x_runtime_atari_800xl::{Atari800xlRuntime, Model};
use emu198x_shell::{
    HostIo, InputEvent, MachineCore, NullAudioSink, NullFrameSink, NullTraceSink, ResetKind,
};

/// Copies POT0-POT3 to $0600, PORTA to $0604 and TRIG0 and TRIG1 to $0605
/// after every completed pot scan.
const PROGRAM: [u8; 58] = [
    0xA9, 0x00, //       LDA #0
    0x8D, 0x02, 0xD3, // STA PACTL    ; $D300 is the direction register
    0x8D, 0x00, 0xD3, // STA PORTA    ; every line an input
    0xA9, 0x04, //       LDA #4
    0x8D, 0x02, 0xD3, // STA PACTL    ; $D300 is the port
    0xA9, 0x03, //       LDA #3
    0x8D, 0x0F, 0xD2, // STA SKCTL    ; run the scan clock
    0x8D, 0x0B, 0xD2, // scan: STA POTGO
    0xAD, 0x08, 0xD2, // wait: LDA ALLPOT
    0xD0, 0xFB, //       BNE wait
    0xA2, 0x03, //       LDX #3
    0xBD, 0x00, 0xD2, // copy: LDA POT0,X
    0x9D, 0x00, 0x06, // STA $0600,X
    0xCA, //             DEX
    0x10, 0xF7, //       BPL copy
    0xAD, 0x00, 0xD3, // LDA PORTA
    0x8D, 0x04, 0x06, // STA $0604
    0xAD, 0x10, 0xD0, // LDA TRIG0
    0x8D, 0x05, 0x06, // STA $0605
    0xAD, 0x11, 0xD0, // LDA TRIG1
    0x8D, 0x06, 0x06, // STA $0606
    0x4C, 0x12, 0xA0, // JMP scan
];

/// What the program last read.
#[derive(Debug, PartialEq, Eq)]
struct Seen {
    pots: [u8; 4],
    port_a: u8,
    triggers: [u8; 2],
}

/// What it reads with nothing plugged in.
const EMPTY: Seen = Seen {
    pots: [228; 4],
    port_a: 0xFF,
    triggers: [1; 2],
};

struct Bench(Atari800xlRuntime);

impl Bench {
    fn new(model: Model) -> Self {
        let mut cartridge = vec![0xEA; 8192];
        cartridge[..PROGRAM.len()].copy_from_slice(&PROGRAM);
        Self(Atari800xlRuntime::new(model, None, None, Some(cartridge), false).expect("cartridge"))
    }

    /// Apply the events, then run long enough for a whole scan that began
    /// after them.
    fn after(&mut self, events: &[InputEvent]) -> Seen {
        for frame in 0..4 {
            self.0
                .run_frame(&mut HostIo {
                    input_events: if frame == 0 { events } else { &[] },
                    frame_sink: &mut NullFrameSink,
                    audio_sink: &mut NullAudioSink,
                    trace_sink: &mut NullTraceSink,
                })
                .expect("frame");
        }
        let machine = self.0.machine().expect("machine");
        let at = |address| machine.peek(address);
        Seen {
            pots: [0x0600, 0x0601, 0x0602, 0x0603].map(at),
            port_a: at(0x0604),
            triggers: [0x0605, 0x0606].map(at),
        }
    }
}

fn button(port: u8, name: &'static str, pressed: bool) -> InputEvent {
    InputEvent::Button {
        port,
        name: name.into(),
        pressed,
    }
}

fn axis(port: u8, name: &'static str, value: i16) -> InputEvent {
    InputEvent::Axis {
        port,
        name: name.into(),
        value,
    }
}

#[test]
fn two_joysticks_move_apart_on_every_model() {
    for model in Model::ALL {
        let mut bench = Bench::new(model);
        assert_eq!(bench.after(&[]), EMPTY, "{model:?}");

        let seen = bench.after(&[button(2, "up", true), button(2, "left", true)]);
        assert_eq!(seen.port_a, 0xAF, "{model:?} jack 2 alone");
        assert_eq!(seen.triggers, [1, 1]);

        let seen = bench.after(&[button(1, "down", true), button(1, "right", true)]);
        assert_eq!(seen.port_a, 0xA5, "{model:?} both jacks");

        let seen = bench.after(&[button(2, "fire", true)]);
        assert_eq!(seen.triggers, [1, 0], "{model:?} jack 2 fire");
        let seen = bench.after(&[button(1, "fire", true), button(2, "fire", false)]);
        assert_eq!(seen.triggers, [0, 1], "{model:?} jack 1 fire");

        let released = ["down", "right", "fire"].map(|name| button(1, name, false));
        let seen = bench.after(&released);
        assert_eq!(seen.port_a, 0xAF, "{model:?} jack 1 released");
        assert_eq!(seen.triggers, [1, 1]);
        assert_eq!(seen.pots, [228; 4], "a joystick is not a paddle");
    }
}

#[test]
fn four_paddles_turn_and_fire_apart_on_every_model() {
    for model in Model::ALL {
        let mut bench = Bench::new(model);
        let seen = bench.after(&[axis(1, "x", i16::MAX)]);
        assert_eq!(seen.pots, [1, 228, 228, 228], "{model:?} clockwise");
        let seen = bench.after(&[
            axis(1, "x", i16::MIN),
            axis(1, "y", 0),
            axis(2, "x", i16::MAX / 2),
            axis(2, "y", i16::MAX),
        ]);
        assert_eq!(seen.pots, [228, 114, 58, 1], "{model:?} all four");
        assert_eq!(seen.port_a, 0xFF, "turning is not pressing");

        for (port, name, port_a) in [
            (1, "trigger", 0xFB),
            (1, "trigger2", 0xF7),
            (2, "trigger", 0xBF),
            (2, "trigger2", 0x7F),
        ] {
            let seen = bench.after(&[button(port, name, true)]);
            assert_eq!(seen.port_a, port_a, "{model:?} jack {port} {name}");
            assert_eq!(seen.triggers, [1, 1], "a paddle has no TRIG line");
            assert_eq!(bench.after(&[button(port, name, false)]).port_a, 0xFF);
        }
    }
}

#[test]
fn a_pointer_turns_the_first_paddle_of_its_jack() {
    let mut bench = Bench::new(Model::A800xlNtsc);
    for (x, count) in [(0, 228), (114, 114), (227, 1)] {
        let at = emu198x_shell::aim_from_pixels(x, 50, 228, 240);
        let seen = bench.after(&[InputEvent::Aim { port: 2, at }]);
        assert_eq!(seen.pots, [228, 228, count, 228], "x {x}");
    }
    let seen = bench.after(&[InputEvent::Aim { port: 2, at: None }]);
    assert_eq!(seen.pots[2], 1, "leaving the picture does not turn it");
}

#[test]
fn a_paddle_stays_where_it_is_through_a_reset() {
    let mut bench = Bench::new(Model::A130xePal);
    bench.after(&[axis(2, "y", 0)]);
    bench.0.reset(ResetKind::Hard);
    assert_eq!(bench.after(&[]).pots, [228, 228, 228, 114]);
}
