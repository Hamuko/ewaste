use std::fmt;

use anstyle::{Ansi256Color, Color, Style};

const LEVEL_1: Style = Style::new().fg_color(Some(Color::Ansi256(Ansi256Color(250))));
const LEVEL_2: Style = Style::new().fg_color(Some(Color::Ansi256(Ansi256Color(229))));
const LEVEL_3: Style = Style::new().fg_color(Some(Color::Ansi256(Ansi256Color(228))));
const LEVEL_4: Style = Style::new().fg_color(Some(Color::Ansi256(Ansi256Color(227))));
const LEVEL_5: Style = Style::new().fg_color(Some(Color::Ansi256(Ansi256Color(226))));
const LEVEL_6: Style = Style::new().fg_color(Some(Color::Ansi256(Ansi256Color(220))));
const LEVEL_7: Style = Style::new().fg_color(Some(Color::Ansi256(Ansi256Color(214))));
const LEVEL_8: Style = Style::new().fg_color(Some(Color::Ansi256(Ansi256Color(208))));
const LEVEL_9: Style = Style::new().fg_color(Some(Color::Ansi256(Ansi256Color(202))));
const LEVEL_10: Style = Style::new().fg_color(Some(Color::Ansi256(Ansi256Color(196))));
const LEVEL_11: Style = Style::new().fg_color(Some(Color::Ansi256(Ansi256Color(160))));
const LEVEL_12: Style = Style::new().fg_color(Some(Color::Ansi256(Ansi256Color(161))));

pub struct FileSize(pub usize);

impl fmt::Display for FileSize {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let size = self.0;
        match size {
            0 => write!(f, "0 B"),
            1..1024 => {
                write!(f, "{LEVEL_1}{} B{LEVEL_1:#}", size)
            }
            1024..262144 => {
                write!(f, "{LEVEL_1}{} KiB{LEVEL_1:#}", size / 1024)
            }
            262144..524288 => {
                write!(f, "{LEVEL_2}{} KiB{LEVEL_2:#}", size / 1024)
            }
            524288..1048576 => {
                write!(f, "{LEVEL_3}{} KiB{LEVEL_3:#}", size / 1024)
            }
            1048576..2097152 => {
                write!(
                    f,
                    "{LEVEL_4}{:.2} MiB{LEVEL_4:#}",
                    (size as f64 / 1048576f64)
                )
            }
            2097152..4194304 => {
                write!(
                    f,
                    "{LEVEL_5}{:.2} MiB{LEVEL_5:#}",
                    (size as f64 / 1048576f64)
                )
            }
            4194304..6291456 => {
                write!(
                    f,
                    "{LEVEL_6}{:.2} MiB{LEVEL_6:#}",
                    (size as f64 / 1048576f64)
                )
            }
            6291456..8388608 => {
                write!(
                    f,
                    "{LEVEL_7}{:.2} MiB{LEVEL_7:#}",
                    (size as f64 / 1048576f64)
                )
            }
            8388608..10485760 => {
                write!(
                    f,
                    "{LEVEL_8}{:.2} MiB{LEVEL_8:#}",
                    (size as f64 / 1048576f64)
                )
            }
            10485760..20971520 => {
                write!(
                    f,
                    "{LEVEL_9}{:.1} MiB{LEVEL_9:#}",
                    (size as f64 / 1048576f64)
                )
            }
            20971520..52428800 => {
                write!(
                    f,
                    "{LEVEL_10}{:.1} MiB{LEVEL_10:#}",
                    (size as f64 / 1048576f64)
                )
            }
            52428800..104857600 => {
                write!(
                    f,
                    "{LEVEL_11}{:.1} MiB{LEVEL_11:#}",
                    (size as f64 / 1048576f64)
                )
            }
            _ => {
                write!(
                    f,
                    "{LEVEL_12}{:.0} MiB{LEVEL_12:#}",
                    (size as f64 / 1048576f64).round()
                )
            }
        }
    }
}
