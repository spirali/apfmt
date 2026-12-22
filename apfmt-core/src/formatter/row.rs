//! Layouts as a table: every row is a complete layout of the same source parts, in source order

use super::{Builder, Formatter, Frag};
use crate::doc::Cost;
use smallvec::SmallVec;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Lines {
    Any,
    Flat,
    Multi,
}

#[derive(Clone, Copy)]
enum Place {
    Same,
    Next,
    Indented,
}

/// A fragment in a row, restricted to some of its layouts. Without a fragment (`&None`), the row
/// has no layout.
#[derive(Clone, Copy)]
pub(crate) struct Part<'f> {
    frag: Option<&'f Frag>,
    lines: Lines,
    place: Place,
}

impl<'f> From<&'f Frag> for Part<'f> {
    fn from(frag: &'f Frag) -> Self {
        Part {
            frag: Some(frag),
            lines: Lines::Any,
            place: Place::Same,
        }
    }
}

impl<'f> From<&'f Option<Frag>> for Part<'f> {
    fn from(frag: &'f Option<Frag>) -> Self {
        Part {
            frag: frag.as_ref(),
            lines: Lines::Any,
            place: Place::Same,
        }
    }
}

pub(crate) fn flat<'f>(part: impl Into<Part<'f>>) -> Part<'f> {
    Part {
        lines: Lines::Flat,
        ..part.into()
    }
}

pub(crate) fn multi_line<'f>(part: impl Into<Part<'f>>) -> Part<'f> {
    Part {
        lines: Lines::Multi,
        ..part.into()
    }
}

pub(crate) fn on_next_line<'f>(part: impl Into<Part<'f>>) -> Part<'f> {
    Part {
        place: Place::Next,
        ..part.into()
    }
}

pub(crate) fn indented_line<'f>(part: impl Into<Part<'f>>) -> Part<'f> {
    Part {
        place: Place::Indented,
        ..part.into()
    }
}

/// One layout of `Formatter::alt_rows`, built with `row!`
pub(crate) struct Row<'f> {
    parts: SmallVec<[Part<'f>; 4]>,
    cost: Option<Cost>,
}

impl<'f> Row<'f> {
    pub fn new(parts: impl IntoIterator<Item = Part<'f>>) -> Self {
        Row {
            parts: parts.into_iter().collect(),
            cost: None,
        }
    }

    pub fn cost(mut self, cost: Cost) -> Self {
        self.cost = Some(cost);
        self
    }
}

/// `row![&a, flat(&b), indented_line(&c)]`
macro_rules! row {
    ($($part:expr),+ $(,)?) => {
        $crate::formatter::row::Row::new([$($crate::formatter::row::Part::from($part)),+])
    };
}
pub(crate) use row;

impl Formatter<'_> {
    /// The layouts of all `rows`, `None` if no row has one. The resolver takes the best, not the
    /// first that fits; of otherwise equal layouts, the one of the later row.
    pub fn alt_rows<'f>(&self, rows: impl IntoIterator<Item = Row<'f>>) -> Option<Frag> {
        rows.into_iter()
            .filter_map(|row| self.format_row(&row))
            .reduce(|a, b| self.alt_frag(a, b))
    }

    fn format_row(&self, row: &Row) -> Option<Frag> {
        // Checked for all parts before any is built
        let has_layout = |part: &Part| {
            part.frag
                .is_some_and(|frag| part.lines != Lines::Flat || self.has_flat_layout(frag))
        };
        if !row.parts.iter().all(has_layout) {
            return None;
        }
        let mut builder = Builder::new(self);
        for part in &row.parts {
            builder.push(self.format_part(part)?);
        }
        let frag = builder.into_frag();
        Some(match row.cost {
            Some(cost) => self.cost(frag, cost),
            None => frag,
        })
    }

    fn format_part(&self, part: &Part) -> Option<Frag> {
        let frag = part.frag?.clone();
        let frag = match part.lines {
            Lines::Any => frag,
            Lines::Flat => self.flat(frag),
            Lines::Multi => self.multi_line(frag),
        };
        Some(match part.place {
            Place::Same => frag,
            Place::Next => self.on_next_line(frag),
            Place::Indented => self.indented_line(frag),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{Row, flat, indented_line, multi_line, on_next_line};
    use crate::config::Config;
    use crate::doc::Cost;
    use crate::formatter::Edge::Word;
    use crate::formatter::{Formatter, Frag};

    /// The best layout of the rows of `a` (`a`, or `a1` / `a2`) and `b`
    fn render(max_width: u32, rows: fn(&Frag, &Frag, &Formatter) -> Option<Frag>) -> String {
        let config = Config {
            max_width,
            ..Config::default()
        };
        let fmt = Formatter::new(&config);
        let a = fmt.alt_frag(fmt.text("aaaa", Word), fmt.text_lines("a1\na2", Word));
        let b = fmt.text("b", Word);
        let mut out = String::new();
        fmt.render_into(rows(&a, &b, &fmt).unwrap(), &mut out);
        out
    }

    #[test]
    fn parts_are_restricted_and_placed() {
        let same = |a: &Frag, b: &Frag, fmt: &Formatter| fmt.alt_rows([row![flat(a), b]]);
        assert_eq!(render(100, same), "aaaa b");
        let next = |a: &Frag, b: &Frag, fmt: &Formatter| {
            fmt.alt_rows([row![multi_line(a), on_next_line(b)]])
        };
        assert_eq!(render(100, next), "a1\na2\nb");
        let indented =
            |a: &Frag, b: &Frag, fmt: &Formatter| fmt.alt_rows([row![flat(a), indented_line(b)]]);
        assert_eq!(render(100, indented), "aaaa\n    b");
    }

    #[test]
    fn best_row_wins() {
        let rows = |a: &Frag, b: &Frag, fmt: &Formatter| {
            fmt.alt_rows([row![flat(a), indented_line(b)], row![flat(a), b]])
        };
        assert_eq!(render(100, rows), "aaaa b");
        assert_eq!(render(5, rows), "aaaa\n    b");
        let costly = |a: &Frag, b: &Frag, fmt: &Formatter| {
            fmt.alt_rows([
                row![flat(a), b].cost(Cost::SPLIT),
                row![flat(a), indented_line(b)],
            ])
        };
        assert_eq!(render(100, costly), "aaaa\n    b");
    }

    #[test]
    fn rows_without_a_layout_are_dropped() {
        let config = Config::default();
        let fmt = Formatter::new(&config);
        let lines = fmt.text_lines("a\nb", Word);
        let missing: Option<Frag> = None;
        assert!(fmt.alt_rows([row![flat(&lines)]]).is_none());
        assert!(fmt.alt_rows([row![&lines, &missing]]).is_none());
        assert!(fmt.alt_rows([row![flat(&lines)], row![&lines]]).is_some());
        assert!(fmt.alt_rows(Vec::<Row>::new()).is_none());
    }
}
