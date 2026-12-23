use std::path::Path;
use std::str::FromStr;

use ra_ap_syntax::Edition;
use serde::Deserialize;
use toml::{Table, Value};

use crate::Error::GenericError;
use crate::config::{BraceStyle, Config, MatchArmLeadingPipes, NewlineStyle};

/// Applies the config file at `path` to `cfg`. In a rustfmt file (a name ending with
/// `rustfmt.toml`), unknown options are ignored; in an apfmt one, they are an error.
pub(crate) fn read_config(path: &Path, cfg: &mut Config) -> crate::Result<()> {
    let toml = TomlConfig::load(path)?;
    if !is_rustfmt_config(path) {
        toml.check_unknown()?;
    }
    toml.apply(cfg);
    Ok(())
}

fn is_rustfmt_config(path: &Path) -> bool {
    path.file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| name.ends_with("rustfmt.toml"))
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct TomlConfig {
    max_width: Option<u32>,
    use_small_heuristics: Option<Heuristics>,
    fn_call_width: Option<u32>,
    attr_fn_like_width: Option<u32>,
    struct_lit_width: Option<u32>,
    struct_variant_width: Option<u32>,
    array_width: Option<u32>,
    chain_width: Option<u32>,
    single_line_if_else_max_width: Option<u32>,
    single_line_let_else_max_width: Option<u32>,
    tab_spaces: Option<u32>,
    blank_lines_upper_bound: Option<u32>,
    short_array_element_width_threshold: Option<u32>,
    trailing_semicolon: Option<bool>,
    match_block_trailing_comma: Option<bool>,
    match_arm_leading_pipes: Option<MatchArmLeadingPipesSetting>,
    fn_single_line: Option<bool>,
    brace_style: Option<BraceStyleSetting>,
    newline_style: Option<NewlineStyleSetting>,
    reorder_modules: Option<bool>,
    format_macro_bodies: Option<bool>,
    edition: Option<EditionSetting>,
    disable_all_formatting: Option<bool>,
    // apfmt's own options, not in rustfmt (or not in rustfmt's meaning)
    trailing_comment_align_threshold: Option<u32>,
    overflow_line_penalty: Option<u32>,
    normalize_comment_sigil_spacing: Option<bool>,
    expr_macros: Option<Vec<String>>,
    /// The options that apfmt does not have
    #[serde(flatten)]
    unknown: Table,
}

fn set_value<T>(out: &mut T, v: Option<T>) {
    if let Some(v) = v {
        *out = v;
    }
}

fn set_value_bound(out: &mut u32, v: Option<u32>, bound: u32) {
    if let Some(v) = v {
        *out = v.min(bound);
    }
}

impl TomlConfig {
    fn load(path: &Path) -> crate::Result<TomlConfig> {
        let toml = std::fs::read_to_string(path)?;
        TomlConfig::parse(&toml)
    }

    fn parse(toml: &str) -> crate::Result<TomlConfig> {
        let cfg: TomlConfig =
            toml::from_str(toml).map_err(|e| GenericError(e.to_string().trim_end().to_string()))?;
        if cfg.max_width == Some(0) {
            return Err(GenericError(
                "`max_width` must be greater than 0".to_string(),
            ));
        }
        Ok(cfg)
    }

    fn check_unknown(&self) -> crate::Result<()> {
        if self.unknown.is_empty() {
            return Ok(());
        }
        let names: Vec<_> = self
            .unknown
            .keys()
            .map(|name| format!("`{name}`"))
            .collect();
        Err(GenericError(format!(
            "unknown options: {}",
            names.join(", ")
        )))
    }

    fn apply(&self, config: &mut Config) {
        set_value(&mut config.tab_spaces, self.tab_spaces);
        set_value(
            &mut config.blank_lines_upper_bound,
            self.blank_lines_upper_bound,
        );
        set_value(
            &mut config.short_array_element_width_threshold,
            self.short_array_element_width_threshold,
        );
        set_value(&mut config.trailing_semicolon, self.trailing_semicolon);
        set_value(
            &mut config.match_block_trailing_comma,
            self.match_block_trailing_comma,
        );
        set_value(
            &mut config.match_arm_leading_pipes,
            self.match_arm_leading_pipes.map(|s| s.0),
        );
        set_value(&mut config.fn_single_line, self.fn_single_line);
        set_value(&mut config.brace_style, self.brace_style.map(|s| s.0));
        set_value(&mut config.newline_style, self.newline_style.map(|s| s.0));
        set_value(&mut config.reorder_modules, self.reorder_modules);
        set_value(&mut config.format_macro_bodies, self.format_macro_bodies);
        set_value(
            &mut config.trailing_comment_align_threshold,
            self.trailing_comment_align_threshold,
        );
        set_value(
            &mut config.overflow_line_penalty,
            self.overflow_line_penalty,
        );
        set_value(
            &mut config.normalize_comment_sigil_spacing,
            self.normalize_comment_sigil_spacing,
        );
        set_value(&mut config.expr_macros, self.expr_macros.clone());
        set_value(&mut config.edition, self.edition.map(|e| e.0));
        set_value(
            &mut config.disable_all_formatting,
            self.disable_all_formatting,
        );
        set_value(&mut config.max_width, self.max_width);
        let w = config.max_width;
        if self.max_width.is_some() || self.use_small_heuristics.is_some() {
            let h = self.use_small_heuristics.unwrap_or(Heuristics::Default);
            h.apply(&mut config.fn_call_width, 60, w, true);
            h.apply(&mut config.attr_fn_like_width, 70, w, true);
            h.apply(&mut config.struct_lit_width, 18, w, false);
            h.apply(&mut config.struct_variant_width, 35, w, false);
            h.apply(&mut config.array_width, 60, w, true);
            h.apply(&mut config.chain_width, 60, w, true);
            h.apply(&mut config.single_line_if_else_max_width, 50, w, false);
            h.apply(&mut config.single_line_let_else_max_width, 50, w, false);
        }

        set_value_bound(&mut config.fn_call_width, self.fn_call_width, w);
        set_value_bound(&mut config.attr_fn_like_width, self.attr_fn_like_width, w);
        set_value_bound(&mut config.struct_lit_width, self.struct_lit_width, w);
        set_value_bound(
            &mut config.struct_variant_width,
            self.struct_variant_width,
            w,
        );
        set_value_bound(&mut config.array_width, self.array_width, w);
        set_value_bound(&mut config.chain_width, self.chain_width, w);
        set_value_bound(
            &mut config.single_line_if_else_max_width,
            self.single_line_if_else_max_width,
            w,
        );
        set_value_bound(
            &mut config.single_line_let_else_max_width,
            self.single_line_let_else_max_width,
            w,
        );
    }
}

/// An edition as a string (as rustfmt requires) or, leniently, as an integer
#[derive(Deserialize, Clone, Copy)]
#[serde(try_from = "Value")]
struct EditionSetting(Edition);

impl TryFrom<Value> for EditionSetting {
    type Error = &'static str;

    fn try_from(value: Value) -> Result<Self, Self::Error> {
        let edition = match value {
            Value::String(s) => Edition::from_str(&s).ok(),
            Value::Integer(n) => Edition::from_str(&n.to_string()).ok(),
            _ => None,
        };
        edition
            .map(EditionSetting)
            .ok_or(r#"expected "2015", "2018", "2021" or "2024""#)
    }
}

#[derive(Clone, Copy, Deserialize)]
#[serde(try_from = "String")]
struct NewlineStyleSetting(NewlineStyle);

impl TryFrom<String> for NewlineStyleSetting {
    type Error = &'static str;

    /// Ignoring the case like rustfmt does
    fn try_from(s: String) -> Result<Self, Self::Error> {
        [
            ("Auto", NewlineStyle::Auto),
            ("Native", NewlineStyle::Native),
            ("Unix", NewlineStyle::Unix),
            ("Windows", NewlineStyle::Windows),
        ]
        .into_iter()
        .find(|(name, _)| name.eq_ignore_ascii_case(&s))
        .map(|(_, style)| NewlineStyleSetting(style))
        .ok_or(r#"expected "Auto", "Native", "Unix" or "Windows""#)
    }
}

#[derive(Clone, Copy, Deserialize)]
#[serde(try_from = "String")]
struct MatchArmLeadingPipesSetting(MatchArmLeadingPipes);

impl TryFrom<String> for MatchArmLeadingPipesSetting {
    type Error = &'static str;

    /// Ignoring the case like rustfmt does
    fn try_from(s: String) -> Result<Self, Self::Error> {
        [
            ("Always", MatchArmLeadingPipes::Always),
            ("Never", MatchArmLeadingPipes::Never),
            ("Preserve", MatchArmLeadingPipes::Preserve),
        ]
        .into_iter()
        .find(|(name, _)| name.eq_ignore_ascii_case(&s))
        .map(|(_, setting)| MatchArmLeadingPipesSetting(setting))
        .ok_or(r#"expected "Always", "Never" or "Preserve""#)
    }
}

#[derive(Clone, Copy, Deserialize)]
#[serde(try_from = "String")]
struct BraceStyleSetting(BraceStyle);

impl TryFrom<String> for BraceStyleSetting {
    type Error = &'static str;

    /// Ignoring the case like rustfmt does
    fn try_from(s: String) -> Result<Self, Self::Error> {
        [
            ("AlwaysNextLine", BraceStyle::AlwaysNextLine),
            ("PreferSameLine", BraceStyle::PreferSameLine),
            ("SameLineWhere", BraceStyle::SameLineWhere),
        ]
        .into_iter()
        .find(|(name, _)| name.eq_ignore_ascii_case(&s))
        .map(|(_, style)| BraceStyleSetting(style))
        .ok_or(r#"expected "AlwaysNextLine", "PreferSameLine" or "SameLineWhere""#)
    }
}

/// How rustfmt derives the width heuristics from `max_width` (its `use_small_heuristics`)
#[derive(Clone, Copy, Deserialize)]
#[serde(try_from = "String")]
enum Heuristics {
    /// Scaled from the defaults for `max_width = 100`
    Default,
    /// All of them are `max_width`
    Max,
    /// No single-line limits: the unlimited ones are `max_width`, the others 0
    Off,
}

impl TryFrom<String> for Heuristics {
    type Error = &'static str;

    /// Ignoring the case like rustfmt does
    fn try_from(s: String) -> Result<Self, Self::Error> {
        [
            ("Default", Heuristics::Default),
            ("Max", Heuristics::Max),
            ("Off", Heuristics::Off),
        ]
        .into_iter()
        .find(|(name, _)| name.eq_ignore_ascii_case(&s))
        .map(|(_, heuristics)| heuristics)
        .ok_or(r#"expected "Default", "Max" or "Off""#)
    }
}

impl Heuristics {
    fn apply(&self, out: &mut u32, default: u32, max_width: u32, unlimited_when_off: bool) {
        *out = match self {
            Heuristics::Default => {
                let ratio = if max_width > 100 {
                    (max_width as f32 / 100.0 * 10.0).round() / 10.0
                } else {
                    1.0
                };
                (default as f32 * ratio).round() as u32
            }
            Heuristics::Max => max_width,
            Heuristics::Off if unlimited_when_off => max_width,
            Heuristics::Off => 0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_utils::TempDir;

    fn apply(toml: &str) -> Config {
        let mut config = Config::default();
        TomlConfig::parse(toml).unwrap().apply(&mut config);
        config
    }

    #[test]
    fn rustfmt_options() {
        let config = apply(
            "max_width = 80\nuse_small_heuristics = \"Max\"\nchain_width = 40\ntab_spaces = 2\n\
             edition = \"2021\"\nmatch_block_trailing_comma = true\nnewline_style = \"windows\"\n\
             brace_style = \"alwaysnextline\"\n",
        );
        assert_eq!(config.max_width, 80);
        assert_eq!(config.fn_call_width, 80);
        assert_eq!(config.chain_width, 40);
        assert_eq!(config.tab_spaces, 2);
        assert_eq!(config.edition, Edition::Edition2021);
        assert!(config.match_block_trailing_comma);
        assert_eq!(config.newline_style, NewlineStyle::Windows);
        assert_eq!(config.brace_style, BraceStyle::AlwaysNextLine);
    }

    #[test]
    fn apfmt_options() {
        let config = apply(
            "trailing_comment_align_threshold = 0\nnormalize_comment_sigil_spacing = true\n\
             overflow_line_penalty = 5\nexpr_macros = [\"check\", \"my_assert\"]\n",
        );
        assert_eq!(config.trailing_comment_align_threshold, 0);
        assert_eq!(config.overflow_line_penalty, 5);
        assert!(config.normalize_comment_sigil_spacing);
        assert_eq!(config.expr_macros, ["check", "my_assert"]);
    }

    #[test]
    fn unknown_option_is_an_error() {
        for toml in ["max_w = 80", "hard_tabs = true", "dump_parse_tree = true"] {
            let config = TomlConfig::parse(toml).unwrap();
            let Err(GenericError(message)) = config.check_unknown() else {
                panic!("`{toml}` is accepted");
            };
            let name = toml.split(' ').next().unwrap();
            assert!(message.contains(&format!("`{name}`")), "{message}");
        }
        assert!(
            TomlConfig::parse("max_width = 80")
                .unwrap()
                .check_unknown()
                .is_ok()
        );
    }

    #[test]
    fn unknown_options_are_ignored_in_rustfmt_config_only() {
        let dir = TempDir::new("read-config", &[]);
        let toml = "hard_tabs = true\nmax_width = 80\n";
        for (name, ok) in [
            ("rustfmt.toml", true),
            (".rustfmt.toml", true),
            ("test.rustfmt.toml", true),
            ("apfmt.toml", false),
            (".apfmt.toml", false),
            ("other.toml", false),
        ] {
            let path = dir.join(name);
            std::fs::write(&path, toml).unwrap();
            let mut config = Config::default();
            assert_eq!(read_config(&path, &mut config).is_ok(), ok, "{name}");
            if ok {
                assert_eq!(config.max_width, 80);
            }
        }
    }

    #[test]
    fn invalid_values_are_errors() {
        for toml in [
            "max_width = 0",
            "max_width = -1",
            "normalize_comment_sigil_spacing = 1",
            "edition = \"2020\"",
        ] {
            assert!(TomlConfig::parse(toml).is_err(), "`{toml}` is accepted");
        }
    }

    fn widths(config: &Config) -> [u32; 8] {
        [
            config.fn_call_width,
            config.attr_fn_like_width,
            config.struct_lit_width,
            config.struct_variant_width,
            config.array_width,
            config.chain_width,
            config.single_line_if_else_max_width,
            config.single_line_let_else_max_width,
        ]
    }

    #[test]
    fn defaults_are_rustfmt_defaults() {
        let config = apply("");
        assert_eq!(config.max_width, 100);
        assert_eq!(widths(&config), [60, 70, 18, 35, 60, 60, 50, 50]);
        assert_eq!(config.edition, Config::default().edition);
        assert!(!config.disable_all_formatting);
    }

    #[test]
    fn simple_options() {
        let config = apply(
            "tab_spaces = 2\nblank_lines_upper_bound = 3\nshort_array_element_width_threshold = 0\n\
             edition = \"2018\"\ndisable_all_formatting = true\ntrailing_semicolon = false\n\
             reorder_modules = false\n",
        );
        assert_eq!(config.tab_spaces, 2);
        assert_eq!(config.blank_lines_upper_bound, 3);
        assert_eq!(config.short_array_element_width_threshold, 0);
        assert_eq!(config.edition, Edition::Edition2018);
        assert!(config.disable_all_formatting);
        assert!(!config.trailing_semicolon);
        assert!(!config.reorder_modules);
    }

    #[test]
    fn edition_as_integer() {
        assert_eq!(apply("edition = 2021").edition, Edition::Edition2021);
    }

    #[test]
    fn heuristics_are_scaled_up_from_max_width() {
        // the ratio 1.55 is rounded to 1.6
        let config = apply("max_width = 155");
        assert_eq!(widths(&config), [96, 112, 29, 56, 96, 96, 80, 80]);
    }

    #[test]
    fn heuristics_are_not_scaled_down() {
        let config = apply("max_width = 50");
        assert_eq!(config.max_width, 50);
        assert_eq!(widths(&config), [60, 70, 18, 35, 60, 60, 50, 50]);
    }

    #[test]
    fn heuristics_max_and_off() {
        let config = apply("max_width = 80\nuse_small_heuristics = \"Max\"");
        assert_eq!(widths(&config), [80; 8]);
        // the case does not matter
        let config = apply("max_width = 80\nuse_small_heuristics = \"off\"");
        assert_eq!(widths(&config), [80, 80, 0, 0, 80, 80, 0, 0]);
    }

    #[test]
    fn explicit_width_overrides_heuristics() {
        let config = apply("fn_call_width = 30\nuse_small_heuristics = \"Max\"");
        assert_eq!(widths(&config), [30, 100, 100, 100, 100, 100, 100, 100]);
    }

    #[test]
    fn explicit_width_is_capped_at_max_width() {
        let config = apply("chain_width = 90\nmax_width = 80");
        assert_eq!(config.chain_width, 80);
    }

    #[test]
    fn malformed_file_changes_nothing() {
        assert!(TomlConfig::parse("max_width = 80\nthis is not toml").is_err());
    }
}
