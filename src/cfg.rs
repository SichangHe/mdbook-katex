//! Configurations for preprocessing KaTeX.
use super::*;

/// Configuration for KaTeX preprocessor,
/// including options for `katex-rs` and feature options.
#[derive(Debug, Deserialize, Serialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct KatexConfig {
    // options for the katex-rust crate
    /// KaTeX output type.
    pub output: String,
    /// Whether to have `\tags` rendered on the left instead of the right.
    pub leqno: bool,
    /// Whether to make display math flush left.
    pub fleqn: bool,
    /// Whether to let KaTeX throw a ParseError for invalid LaTeX.
    pub throw_on_error: bool,
    /// Color used for invalid LaTeX.
    pub error_color: String,
    /// Specifies a minimum thickness, in ems.
    pub min_rule_thickness: f64,
    /// Max size for user-specified sizes.
    pub max_size: f64,
    /// Limit the number of macro expansions to the specified number.
    pub max_expand: usize,
    /// Whether to trust users' input.
    pub trust: bool,
    // other options
    /// Do not inject KaTeX CSS headers.
    pub no_css: bool,
    /// Include math source in rendered HTML.
    pub include_src: bool,
    /// Path to macro file.
    pub macros: Option<String>,
    /// Delimiter for math display block.
    pub block_delimiter: Delimiter,
    /// Delimiter for math inline block.
    pub inline_delimiter: Delimiter,
    /// Use katex.rs to pre-render math equations.
    pub pre_render: bool,
}

impl Default for KatexConfig {
    fn default() -> KatexConfig {
        KatexConfig {
            // default options for the katex-rust crate
            // uses defaults specified in: https://katex.org/docs/options.html
            output: "html".into(),
            leqno: false,
            fleqn: false,
            throw_on_error: true,
            error_color: String::from("#cc0000"),
            min_rule_thickness: -1.0,
            max_size: f64::INFINITY,
            max_expand: 1000,
            trust: false,
            // other options
            no_css: false,
            include_src: false,
            macros: None,
            block_delimiter: Delimiter::same("$$".into()),
            inline_delimiter: Delimiter::same("$".into()),
            pre_render: true,
        }
    }
}

impl KatexConfig {
    /// Generate extra options for the preprocessor.
    pub fn build_extra_opts(&self) -> ExtraOpts {
        ExtraOpts {
            include_src: self.include_src,
            block_delimiter: self.block_delimiter.clone(),
            inline_delimiter: self.inline_delimiter.clone(),
        }
    }
}

/// Keys mdBook itself reads from a preprocessor's table.
const MDBOOK_KEYS: [&str; 5] = ["after", "before", "command", "optional", "renderers"];

/// Keys of `raw` which are neither KaTeX options nor mdBook's own.
pub(crate) fn unknown_keys(raw: &toml::Value) -> Vec<&str> {
    // An unset `macros` would be missing among the known options.
    let all_set = KatexConfig {
        macros: Some(String::new()),
        ..KatexConfig::default()
    };
    let known = toml::Value::try_from(all_set).expect("the default options are valid TOML");
    raw.as_table()
        .into_iter()
        .flat_map(|table| table.keys())
        .map(String::as_str)
        .filter(|key| known.get(key).is_none() && !MDBOOK_KEYS.contains(key))
        .collect()
}

/// Extract configuration for katex preprocessor from `book_cfg`.
/// Warns about unknown options, and about an invalid value, which resets all options to their defaults.
pub fn get_config(
    book_cfg: &mdbook_preprocessor::config::Config,
) -> Result<KatexConfig, toml::de::Error> {
    let Some(raw) = book_cfg
        .get::<toml::Value>("preprocessor.katex")
        .unwrap_or_default()
    else {
        return Ok(KatexConfig::default());
    };
    for key in unknown_keys(&raw) {
        warn!("Ignoring the unknown option `{key}` in `[preprocessor.katex]`.");
    }
    let cfg: KatexConfig = raw.try_into().unwrap_or_else(|why| {
        warn!("Invalid `[preprocessor.katex]`, using the defaults for all its options: {why}");
        KatexConfig::default()
    });
    if cfg.pre_render && !matches!(cfg.output.as_str(), "html" | "mathml" | "htmlAndMathml") {
        warn!(
            "Invalid KaTeX output `{}`, using the defaults for all KaTeX options.",
            cfg.output
        );
        return Ok(KatexConfig::default());
    }
    for delim in [&cfg.inline_delimiter, &cfg.block_delimiter] {
        if delim.left.is_empty() || delim.right.is_empty() {
            warn!("Empty math delimiter, using the defaults for all KaTeX options.");
            return Ok(KatexConfig {
                pre_render: cfg!(feature = "pre-render"),
                ..KatexConfig::default()
            });
        }
    }
    Ok(cfg)
}
