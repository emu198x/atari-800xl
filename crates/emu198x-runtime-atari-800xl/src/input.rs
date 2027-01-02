//! Atari 800XL keyboard input mapping.
//!
//! Unlike a scanned key matrix, the Atari keyboard is read by POKEY, which
//! presents a single KBCODE register (bits 0-5 = key, bit 6 = Shift, bit 7 =
//! Ctrl) plus a keyboard interrupt. So a host key name maps to one complete
//! scan code, with Shift baked in only for the shifted *symbols*. The OS
//! converts KBCODE to ATASCII, applying SHFLOK (the caps-lock shadow) to set
//! letter case — so letters arrive uppercase on a freshly-booted machine,
//! which is the normal Atari BASIC experience, and both `"A"` and `"a"` map
//! to the same shift-less code.
//!
//! Scan codes are taken from the OS keyboard table (XL OS ROM, $FB51): the
//! unshifted table for the base codes, the shift table for the shifted
//! symbols. Key names are single characters (the literal character to type)
//! plus a few multi-letter names for non-printing keys.
//!
//! # Controllers
//!
//! `port` is the number on the controller jack, 1 or 2; 0 means jack 1 too.
//! Events for any other port are dropped. `Key` events drive jack 1.
//!
//! - Joystick: `Button` events `up`, `down`, `left`, `right` and `fire`.
//! - Paddles, two to a jack: an `Axis` event `x` turns the jack's first paddle
//!   and `y` its second, positive clockwise. Their buttons are `Button` events
//!   `trigger` and `trigger2`.
//! - An `Aim` event turns the first paddle, from fully anticlockwise at the
//!   left of the picture to fully clockwise at the right, so that a mouse can
//!   stand in for one. Aiming off the picture leaves the paddle where it was.
//!
//! A jack is empty until one of its paddles is turned.

use crate::machine::Atari800xlMachine as Atari800xl;
use emu198x_shell::{InputEvent, aim_to_pixels};

/// Shift modifier bit in a POKEY scan code. Bit 6, not bit 7 — bit 7 is
/// Control, and sending a shifted symbol with it set asks the OS for the
/// Control version of the key instead. Some of those are commands: `Ctrl-1`
/// freezes the display, so one mis-sent `!` swallows everything typed after
/// it.
const SHIFT: u8 = 0x40;

/// The count a fully anticlockwise paddle reads; fully clockwise is 1.
const PADDLE_MAX: u8 = 228;

/// Steps between a paddle's two ends.
const PADDLE_TRAVEL: u8 = PADDLE_MAX - 1;

/// What is held or turned on one controller jack.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Jack {
    up: bool,
    down: bool,
    left: bool,
    right: bool,
    fire: bool,
    /// The buttons of the jack's two paddles.
    triggers: [bool; 2],
    /// Where the jack's two paddles are turned to, once they have been.
    paddles: [Option<u8>; 2],
}

/// Host-side mirror of the controllers in both jacks and the three console
/// keys (Start / Select / Option), re-applied via the machine's full-state
/// setters on every event.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct ControllerCache {
    jacks: [Jack; 2],
    start: bool,
    select: bool,
    option: bool,
}

impl ControllerCache {
    fn apply(self, machine: &mut Atari800xl) {
        for (port, jack) in self.jacks.into_iter().enumerate() {
            // The paddle buttons share the left and right lines.
            let [first, second] = jack.triggers;
            machine.set_controller_joystick(
                port,
                jack.up,
                jack.down,
                jack.left || first,
                jack.right || second,
            );
            machine.set_controller_fire(port, jack.fire);
        }
        machine.set_console_keys(self.start, self.select, self.option);
    }

    /// Put every paddle that has been turned back where it was.
    pub(crate) fn turn_paddles(self, machine: &mut Atari800xl) {
        let paddles = self.jacks.into_iter().flat_map(|jack| jack.paddles);
        for (paddle, count) in (0..).zip(paddles) {
            if let Some(count) = count {
                machine.set_paddle(paddle, count);
            }
        }
    }

    /// Records a digital control by name. Returns `true` when the name
    /// mapped to a control on a jack that exists, or to a console key.
    fn set_control(&mut self, port: u8, name: &str, pressed: bool) -> bool {
        match name {
            "start" => self.start = pressed,
            "select" => self.select = pressed,
            "option" => self.option = pressed,
            _ => {
                let Some(jack) = jack_index(port) else {
                    return false;
                };
                let jack = &mut self.jacks[jack];
                match name {
                    "up" | "arrowup" => jack.up = pressed,
                    "down" | "arrowdown" => jack.down = pressed,
                    "left" | "arrowleft" => jack.left = pressed,
                    "right" | "arrowright" => jack.right = pressed,
                    "fire" | "fire1" | "button" => jack.fire = pressed,
                    "trigger" | "trigger1" => jack.triggers[0] = pressed,
                    "trigger2" => jack.triggers[1] = pressed,
                    _ => return false,
                }
            }
        }
        true
    }

    /// Records where a paddle is turned to. Returns `true` when the jack
    /// exists.
    fn set_paddle(&mut self, port: u8, paddle: usize, count: u8) -> bool {
        let Some(jack) = jack_index(port) else {
            return false;
        };
        self.jacks[jack].paddles[paddle] = Some(count);
        true
    }
}

/// The jack an input port names: 1 and 2 are the numbers on the machine, and 0
/// is the main controller on every machine.
fn jack_index(port: u8) -> Option<usize> {
    match port {
        0 | 1 => Some(0),
        2 => Some(1),
        _ => None,
    }
}

/// Which of a jack's two paddles an axis turns.
fn paddle_index(name: &str) -> Option<usize> {
    match name {
        "x" | "horizontal" | "pot0" | "paddle0" => Some(0),
        "y" | "vertical" | "pot1" | "paddle1" => Some(1),
        _ => None,
    }
}

/// The count for a paddle turned by a signed axis, positive clockwise. The
/// count falls as the knob turns clockwise: "Mapping the Atari" (Ian Chadwick,
/// 1985), PADDL0.
fn axis_to_count(value: i16) -> u8 {
    let turn = i32::from(value) - i32::from(i16::MIN); // 0..=65535
    let steps = (turn * i32::from(PADDLE_TRAVEL) + 32767) / 65535;
    PADDLE_MAX - u8::try_from(steps).unwrap_or(PADDLE_TRAVEL)
}

/// The count for a paddle standing under a horizontal position.
fn aim_to_count(at: (i16, i16)) -> u8 {
    let (turn, _) = aim_to_pixels(at, u32::from(PADDLE_TRAVEL) + 1, 1);
    PADDLE_MAX - u8::try_from(turn).unwrap_or(PADDLE_TRAVEL)
}

/// Apply one host input event. `Key` presses latch a POKEY scan code and
/// raise the keyboard interrupt; releases clear the "key down" status.
/// `Button` (and arrow / fire / console names arriving as `Key`) drive the
/// joysticks, paddle buttons and console keys; `Axis` and `Aim` turn the
/// paddles.
pub(crate) fn apply_input_event(
    machine: &mut Atari800xl,
    cache: &mut ControllerCache,
    event: &InputEvent,
) {
    match event {
        InputEvent::Key { name, pressed } => {
            if let Some(code) = key_scancode(name.as_ref()) {
                if *pressed {
                    machine.press_key(code);
                } else {
                    machine.release_key();
                }
            } else {
                // Not a keyboard key — try it as a joystick / console name.
                apply_digital(machine, cache, 1, name, *pressed);
            }
        }
        InputEvent::Button {
            port,
            name,
            pressed,
        } => apply_digital(machine, cache, *port, name, *pressed),
        InputEvent::Axis { port, name, value } => {
            if let Some(paddle) = paddle_index(&name.to_ascii_lowercase())
                && cache.set_paddle(*port, paddle, axis_to_count(*value))
            {
                cache.turn_paddles(machine);
            }
        }
        InputEvent::Aim { port, at: Some(at) } => {
            if cache.set_paddle(*port, 0, aim_to_count(*at)) {
                cache.turn_paddles(machine);
            }
        }
        _ => {}
    }
}

/// Record a digital control by name and, if it mapped, push the whole
/// controller state to the machine.
fn apply_digital(
    machine: &mut Atari800xl,
    cache: &mut ControllerCache,
    port: u8,
    name: &str,
    pressed: bool,
) {
    if cache.set_control(port, &name.to_ascii_lowercase(), pressed) {
        cache.apply(machine);
    }
}

/// Map a host key name to a complete POKEY scan code (with Shift baked in).
/// Single-character names are the literal character to type; multi-letter
/// names cover the non-printing keys. Returns `None` for unmapped names.
fn key_scancode(name: &str) -> Option<u8> {
    // Non-printing keys (case-insensitive).
    match name.to_ascii_lowercase().as_str() {
        "return" | "enter" => return Some(0x0C),
        "space" => return Some(0x21),
        "esc" | "escape" => return Some(0x1C),
        "tab" => return Some(0x2C),
        "delete" | "backspace" | "del" => return Some(0x34),
        "caps" | "capslower" => return Some(0x3C),
        _ => {}
    }
    // Printing characters: exactly one char.
    let mut chars = name.chars();
    let c = chars.next()?;
    if chars.next().is_some() {
        return None; // multi-char name we don't recognise
    }
    char_scancode(c)
}

/// Whether a `Key` event called `name` reaches the keyboard, a console key or
/// the first joystick.
pub(crate) fn knows_name(name: &str) -> bool {
    key_scancode(name).is_some()
        || ControllerCache::default().set_control(1, &name.to_ascii_lowercase(), true)
}

/// Whether pressing `c`'s key prints `c`. The `}` name is Shift+`<`, the key
/// marked CLEAR, which empties the screen and prints nothing.
pub(crate) fn types_a_character(c: char) -> bool {
    c != '}' && char_scancode(c).is_some()
}

/// POKEY scan code for a single printable character, Shift baked in where the
/// character lives in the shift table.
fn char_scancode(c: char) -> Option<u8> {
    // Letters carry no Shift: the OS applies SHFLOK (caps lock) to set the
    // case, so the bare key code is correct for both `a` and `A`. On a
    // freshly-booted machine caps lock is on, so letters arrive uppercase —
    // which is what Atari BASIC keywords need. (Pressing Shift with a letter
    // would *invert* the lock and yield lowercase, so we never do it here.)
    if c.is_ascii_alphabetic() {
        return letter_scancode(c.to_ascii_lowercase());
    }
    Some(match c {
        '0' => 0x32,
        '1' => 0x1F,
        '2' => 0x1E,
        '3' => 0x1A,
        '4' => 0x18,
        '5' => 0x1D,
        '6' => 0x1B,
        '7' => 0x33,
        '8' => 0x35,
        '9' => 0x30,
        // Unshifted symbols.
        ';' => 0x02,
        '+' => 0x06,
        '*' => 0x07,
        '-' => 0x0E,
        '=' => 0x0F,
        ',' => 0x20,
        ' ' => 0x21,
        '.' => 0x22,
        '/' => 0x26,
        '<' => 0x36,
        '>' => 0x37,
        // Shifted symbols (base code + Shift).
        ':' => 0x02 | SHIFT,
        '\\' => 0x06 | SHIFT,
        '^' => 0x07 | SHIFT,
        '_' => 0x0E | SHIFT,
        '|' => 0x0F | SHIFT,
        '[' => 0x20 | SHIFT,
        ']' => 0x22 | SHIFT,
        '?' => 0x26 | SHIFT,
        '$' => 0x18 | SHIFT,
        '#' => 0x1A | SHIFT,
        '&' => 0x1B | SHIFT,
        '%' => 0x1D | SHIFT,
        '"' => 0x1E | SHIFT,
        '!' => 0x1F | SHIFT,
        '(' => 0x30 | SHIFT,
        ')' => 0x32 | SHIFT,
        '\'' => 0x33 | SHIFT,
        '@' => 0x35 | SHIFT,
        '}' => 0x36 | SHIFT,
        _ => return None,
    })
}

/// Base scan code for a lowercase letter (XL OS unshifted keyboard table).
fn letter_scancode(c: char) -> Option<u8> {
    Some(match c {
        'a' => 0x3F,
        'b' => 0x15,
        'c' => 0x12,
        'd' => 0x3A,
        'e' => 0x2A,
        'f' => 0x38,
        'g' => 0x3D,
        'h' => 0x39,
        'i' => 0x0D,
        'j' => 0x01,
        'k' => 0x05,
        'l' => 0x00,
        'm' => 0x25,
        'n' => 0x23,
        'o' => 0x08,
        'p' => 0x0A,
        'q' => 0x2F,
        'r' => 0x28,
        's' => 0x3E,
        't' => 0x2D,
        'u' => 0x0B,
        'v' => 0x10,
        'w' => 0x2E,
        'x' => 0x16,
        'y' => 0x2B,
        'z' => 0x17,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::{
        ControllerCache, SHIFT, aim_to_count, axis_to_count, char_scancode, key_scancode,
        knows_name, types_a_character,
    };
    use emu198x_shell::aim_from_pixels;

    #[test]
    fn controller_maps_joystick_fire_and_console() {
        let mut cache = ControllerCache::default();
        assert!(cache.set_control(1, "up", true));
        assert!(cache.jacks[0].up);
        assert!(cache.set_control(0, "arrowright", true));
        assert!(cache.jacks[0].right);
        assert!(cache.set_control(1, "fire", true));
        assert!(cache.jacks[0].fire);
        assert!(cache.set_control(1, "select", true));
        assert!(cache.select);
        assert!(cache.set_control(1, "up", false));
        assert!(!cache.jacks[0].up);
        assert_eq!(cache.jacks[1], super::Jack::default());
        // Names that aren't controls are rejected (so `Key` falls back to the
        // keyboard table instead).
        assert!(!cache.set_control(1, "a", true));
        assert!(!cache.set_control(1, "return", true));
    }

    #[test]
    fn ports_are_numbered_as_on_the_machine_and_the_rest_are_dropped() {
        let mut cache = ControllerCache::default();
        assert!(cache.set_control(2, "left", true));
        assert!(cache.set_paddle(2, 1, 7));
        assert!(cache.jacks[1].left);
        assert_eq!(cache.jacks[1].paddles, [None, Some(7)]);
        assert_eq!(cache.jacks[0], super::Jack::default());
        assert!(!cache.set_control(3, "left", true));
        assert!(!cache.set_paddle(3, 0, 7));
        // The console keys belong to no jack.
        assert!(cache.set_control(3, "start", true));
    }

    #[test]
    fn a_paddle_count_falls_from_228_to_1_clockwise() {
        for (value, count) in [(i16::MIN, 228), (0, 114), (i16::MAX, 1)] {
            assert_eq!(axis_to_count(value), count, "axis {value}");
        }
        for (x, count) in [(0, 228), (114, 114), (227, 1)] {
            let at = aim_from_pixels(x, 0, 228, 1).expect("on the picture");
            assert_eq!(aim_to_count(at), count, "x {x}");
        }
    }

    /// The 800XL has no key for these, and Shift+`<` clears the screen.
    #[test]
    fn a_character_with_no_key_is_refused() {
        for c in ['{', '}', '~', '`', '£', '\u{1}'] {
            assert!(!types_a_character(c), "{c:?}");
        }
        for c in ['A', 'a', '0', '"', '|', '<', ' '] {
            assert!(types_a_character(c), "{c:?}");
        }
    }

    #[test]
    fn a_name_no_key_or_control_has_is_not_valid() {
        for name in ["Return", "a", "}", "start", "up", "esc"] {
            assert!(knows_name(name), "{name}");
        }
        for name in ["", "f1", "~", "nonsense"] {
            assert!(!knows_name(name), "{name}");
        }
    }

    #[test]
    fn letters_use_bare_code_regardless_of_case() {
        // Case is set by the machine's caps-lock (SHFLOK), not the Shift bit,
        // so both cases of a letter share the same shift-less scan code.
        assert_eq!(char_scancode('a'), Some(0x3F));
        assert_eq!(char_scancode('A'), Some(0x3F));
        assert_eq!(char_scancode('z'), Some(0x17));
        assert_eq!(char_scancode('Z'), Some(0x17));
    }

    #[test]
    fn digits_and_unshifted_symbols() {
        assert_eq!(char_scancode('0'), Some(0x32));
        assert_eq!(char_scancode('7'), Some(0x33));
        assert_eq!(char_scancode('*'), Some(0x07));
        assert_eq!(char_scancode(' '), Some(0x21));
    }

    /// Written against the hardware's own bit numbering rather than against
    /// `SHIFT`, so the constant cannot quietly define itself as correct. In
    /// KBCODE, bit 6 is Shift and bit 7 is Control; setting bit 7 asks the OS
    /// for the Control version of the key, which for several of these is a
    /// command rather than a character.
    #[test]
    fn shifted_symbols_set_kbcode_bit_six_and_leave_bit_seven_clear() {
        for (ch, base) in [('"', 0x1E), ('!', 0x1F), ('?', 0x26), ('(', 0x30)] {
            let code = char_scancode(ch).expect("mapped");
            assert_eq!(code & 0x3F, base, "{ch} scan code");
            assert_eq!(code & 0x40, 0x40, "{ch} must set the Shift bit");
            assert_eq!(code & 0x80, 0x00, "{ch} must leave the Control bit clear");
        }
        assert_eq!(SHIFT, 0x40);
    }

    #[test]
    fn named_keys() {
        assert_eq!(key_scancode("Return"), Some(0x0C));
        assert_eq!(key_scancode("ENTER"), Some(0x0C));
        assert_eq!(key_scancode("space"), Some(0x21));
        assert_eq!(key_scancode("Esc"), Some(0x1C));
        assert_eq!(key_scancode("Delete"), Some(0x34));
    }

    #[test]
    fn single_char_names_round_trip() {
        assert_eq!(key_scancode("A"), Some(0x3F));
        assert_eq!(key_scancode("5"), Some(0x1D));
        assert_eq!(key_scancode("unknownlongname"), None);
        assert_eq!(key_scancode("`"), None);
    }
}
