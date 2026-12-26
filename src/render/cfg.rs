//! Extra configurations for pre-rendering KaTeX.
use katex::{macros::MacroDefinition, OutputFormat, Settings, TrustSetting};

use super::*;

impl KatexConfig {
    /// Configured output type.
    /// Defaults to `Html`, can also be `Mathml` or `HtmlAndMathml`.
    pub fn output_type(&self) -> OutputFormat {
        match self.output.as_str() {
            "html" => OutputFormat::Html,
            "mathml" => OutputFormat::Mathml,
            "htmlAndMathml" => OutputFormat::HtmlAndMathml,
            other => {
                error!(
"[preprocessor.katex]: `{other}` is not a valid choice for `output`! Please check your `book.toml`.
Defaulting to `html`. Other valid choices for output are `mathml` and `htmlAndMathml`."
                );
                OutputFormat::Html
            }
        }
    }

    /// From `root`, load macros as a `HashMap`.
    pub fn load_macros<P>(&self, root: P) -> HashMap<String, String>
    where
        P: AsRef<Path>,
    {
        load_macros(root, &self.macros)
    }

    /// Given `macros`, generate `(inline_opts, display_opts)`.
    /// `Settings` is not `Sync`, so each thread needs its own.
    pub fn build_opts_from_macros(&self, macros: &HashMap<String, String>) -> (Settings, Settings) {
        let build = |display_mode| {
            Settings::builder()
                .display_mode(display_mode)
                .output(self.output_type())
                .leqno(self.leqno)
                .fleqn(self.fleqn)
                .throw_on_error(self.throw_on_error)
                .error_color(self.error_color.clone())
                .macros(
                    macros
                        .iter()
                        .map(|(name, body)| (name.clone(), MacroDefinition::String(body.clone())))
                        .collect(),
                )
                .min_rule_thickness(self.min_rule_thickness)
                .max_size(self.max_size)
                .max_expand(self.max_expand)
                .trust(TrustSetting::Bool(self.trust))
                .build()
        };
        (build(false), build(true))
    }
}

/// Load macros from `root`/`macros_path` into a `HashMap`.
fn load_macros<P>(root: P, macros_path: &Option<String>) -> HashMap<String, String>
where
    P: AsRef<Path>,
{
    // load macros as a HashMap
    let mut map = HashMap::new();
    if let Some(path) = get_macro_path(root, macros_path) {
        let macro_str = load_as_string(&path);
        parse_macros(&macro_str, &mut map);
    }
    map
}

fn parse_macros(macro_str: &str, map: &mut HashMap<String, String>) {
    for line in macro_str.lines().filter(|line| line.starts_with('\\')) {
        if let Some((name, body)) = line.split_once(':') {
            map.insert(name.into(), body.into());
        } else {
            warn!("Skipping the KaTeX macro without a colon: `{line}`");
        }
    }
}

#[test]
fn malformed_macro_does_not_discard_valid_windows_lines() {
    let mut map = HashMap::new();
    parse_macros("\\bad\r\n\\ok:a:b\r\n", &mut map);
    assert_eq!(map, HashMap::from([("\\ok".into(), "a:b".into())]));
}

/// Absolute path of the macro file.
pub fn get_macro_path<P>(root: P, macros_path: &Option<String>) -> Option<PathBuf>
where
    P: AsRef<Path>,
{
    macros_path
        .as_ref()
        .map(|path| root.as_ref().join(PathBuf::from(path)))
}

/// Read file at `path`. Panics if it cannot, so that the build stops rather than
/// publish formulas without their macros.
pub fn load_as_string(path: &Path) -> String {
    std::fs::read_to_string(path)
        .unwrap_or_else(|why| panic!("couldn't read KaTeX macros from {}: {why}", path.display()))
}
