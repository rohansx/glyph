use markdown::{to_html_with_options, Options};

pub fn render_body(src: &str) -> anyhow::Result<String> {
    to_html_with_options(src, &Options::gfm()).map_err(|e| anyhow::anyhow!("{}", e))
}

pub fn assemble_html(title: &str, body: &str, css: &str) -> String {
    format!(
        r#"<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8" />
  <meta name="viewport" content="width=device-width, initial-scale=1" />
  <title>{title}</title>
  <style>{css}</style>
</head>
<body>
  <main class="glyph-doc">
    {body}
  </main>
</body>
</html>
"#
    )
}
