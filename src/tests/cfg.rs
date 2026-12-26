use super::*;

fn katex_table(options: &str) -> toml::Value {
    toml::from_str(options).unwrap()
}

#[test]
fn every_documented_option_is_known() {
    // Git may check the README out with Windows line endings.
    let readme = include_str!("../../README.md").replace('\r', "");
    let (_, sample) = readme
        .split_once("the default configuration:\n\n```toml\n")
        .unwrap();
    let (sample, _) = sample.split_once("```").unwrap();
    let raw = katex_table(sample);
    let raw = &raw["preprocessor"]["katex"];
    assert!(raw.as_table().unwrap().len() > 10);
    assert!(unknown_keys(raw).is_empty());
    let raw = katex_table(
        "macros = \"m.txt\"\nmax-size = 2.0\ncommand = \"c\"\nbefore = []\nrenderers = []\noptional = true",
    );
    assert!(unknown_keys(&raw).is_empty());
}

#[test]
fn misspelt_options_are_unknown() {
    let raw = katex_table("leq-no = true\nleqno = true\nmax_size = 1.0");
    assert_eq!(unknown_keys(&raw), ["leq-no", "max_size"]);
}

#[test]
fn invalid_output_resets_all_options() {
    let cfg = "[preprocessor.katex]\nno-css = true\noutput = 'other'"
        .parse()
        .unwrap();
    assert!(!get_config(&cfg).unwrap().no_css);
}

#[test]
fn an_invalid_value_resets_all_options() {
    let book = "[preprocessor.katex]\nfleqn = true\nleqno = ";
    let fleqn = |leqno: &str| {
        let book_cfg = format!("{book}{leqno}").parse().unwrap();
        get_config(&book_cfg).unwrap().fleqn
    };
    assert!(fleqn("true"));
    assert!(!fleqn("\"yes\""));
}

#[test]
#[cfg(not(feature = "pre-render"))]
fn empty_delimiter_in_escape_only_binary() -> Result<()> {
    let input = br#"[{"root":".","renderer":"html","mdbook_version":"0.5.4",
        "config":{"preprocessor":{"katex":{"pre-render":false,
        "inline-delimiter":{"left":"","right":"}"}}}}},{"items":[]}]"#;
    let (ctx, book) = mdbook_preprocessor::parse_input(&input[..])?;
    KatexProcessor.run(&ctx, book)?;
    Ok(())
}

#[test]
fn empty_delimiters_reset_all_options() {
    for key in ["inline-delimiter", "block-delimiter"] {
        for (left, right) in [("", "]"), ("[", "")] {
            let cfg = format!(
                "[preprocessor.katex]\nno-css = true\n{key} = {{left='{left}', right='{right}'}}"
            )
            .parse()
            .unwrap();
            assert!(!get_config(&cfg).unwrap().no_css);
        }
    }
}
