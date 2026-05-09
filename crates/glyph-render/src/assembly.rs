use markdown::{mdast::Node, to_mdast, ParseOptions};
use std::fmt::Write;
use syntect::easy::HighlightLines;
use syntect::highlighting::{Theme, ThemeSet};
use syntect::html::{styled_line_to_highlighted_html, IncludeBackground};
use syntect::parsing::SyntaxSet;

pub fn render_body(src: &str) -> anyhow::Result<String> {
    let mut opts = ParseOptions::gfm();
    opts.constructs.frontmatter = true;
    let root = to_mdast(src, &opts).map_err(|e| anyhow::anyhow!("{}", e))?;
    let mut out = String::new();
    let ss = SyntaxSet::load_defaults_newlines();
    let ts = ThemeSet::load_defaults();
    let theme = ts.themes.get("InspiredGitHub").unwrap_or_else(|| {
        ts.themes.values().next().expect("at least one theme")
    });
    render_node(&root, &mut out, &ss, theme)?;
    Ok(out)
}

fn render_node(n: &Node, out: &mut String, ss: &SyntaxSet, theme: &Theme) -> anyhow::Result<()> {
    match n {
        Node::Root(r) => {
            for c in &r.children { render_node(c, out, ss, theme)?; }
        }
        Node::Paragraph(p) => {
            out.push_str("<p>");
            for c in &p.children { render_inline(c, out)?; }
            out.push_str("</p>\n");
        }
        Node::Heading(h) => {
            let text = inline_to_text(&h.children);
            let slug = slugify(&text);
            write!(out, "<h{} id=\"{}\">", h.depth, slug)?;
            for c in &h.children { render_inline(c, out)?; }
            writeln!(out, "</h{}>", h.depth)?;
        }
        Node::Code(c) => {
            let lang = c.lang.as_deref().unwrap_or("");
            let syntax = ss.find_syntax_by_token(lang)
                .unwrap_or_else(|| ss.find_syntax_plain_text());
            let mut h = HighlightLines::new(syntax, theme);
            writeln!(out, "<pre><code class=\"lang-{}\">", html_escape(lang))?;
            for line in c.value.split_inclusive('\n') {
                match h.highlight_line(line, ss) {
                    Ok(regions) => match styled_line_to_highlighted_html(&regions, IncludeBackground::No) {
                        Ok(s) => out.push_str(&s),
                        Err(_) => out.push_str(&html_escape(line)),
                    },
                    Err(_) => out.push_str(&html_escape(line)),
                }
            }
            // syntect output ends with \n; add the closing tags
            writeln!(out, "</code></pre>")?;
        }
        Node::List(l) => {
            let tag = if l.ordered { "ol" } else { "ul" };
            writeln!(out, "<{}>", tag)?;
            for c in &l.children { render_node(c, out, ss, theme)?; }
            writeln!(out, "</{}>", tag)?;
        }
        Node::ListItem(li) => {
            out.push_str("<li>");
            for c in &li.children {
                // List items often wrap their content in a paragraph; unwrap single-paragraph items
                if let Node::Paragraph(p) = c {
                    for inline in &p.children { render_inline(inline, out)?; }
                } else {
                    render_node(c, out, ss, theme)?;
                }
            }
            out.push_str("</li>\n");
        }
        Node::Blockquote(b) => {
            out.push_str("<blockquote>\n");
            for c in &b.children { render_node(c, out, ss, theme)?; }
            out.push_str("</blockquote>\n");
        }
        Node::ThematicBreak(_) => {
            out.push_str("<hr />\n");
        }
        Node::Table(t) => {
            out.push_str("<table>\n");
            for (i, row) in t.children.iter().enumerate() {
                if let Node::TableRow(tr) = row {
                    let is_header = i == 0;
                    if is_header {
                        out.push_str("<thead>\n");
                    } else if i == 1 {
                        out.push_str("<tbody>\n");
                    }
                    out.push_str("<tr>");
                    for cell in &tr.children {
                        if let Node::TableCell(tc) = cell {
                            let tag = if is_header { "th" } else { "td" };
                            write!(out, "<{}>", tag)?;
                            for inline in &tc.children { render_inline(inline, out)?; }
                            write!(out, "</{}>", tag)?;
                        }
                    }
                    out.push_str("</tr>\n");
                    if is_header { out.push_str("</thead>\n"); }
                }
            }
            // close tbody if there were body rows
            if t.children.len() > 1 { out.push_str("</tbody>\n"); }
            out.push_str("</table>\n");
        }
        Node::Html(h) => {
            // Pass-through raw html (used for things like <details>)
            out.push_str(&h.value);
            out.push('\n');
        }
        // Unrecognized block nodes — silently skip in v0.1
        _ => {}
    }
    Ok(())
}

pub fn inline_to_text(nodes: &[Node]) -> String {
    let mut s = String::new();
    for n in nodes {
        match n {
            Node::Text(t) => s.push_str(&t.value),
            Node::Strong(x) => s.push_str(&inline_to_text(&x.children)),
            Node::Emphasis(x) => s.push_str(&inline_to_text(&x.children)),
            Node::InlineCode(c) => s.push_str(&c.value),
            Node::Link(l) => s.push_str(&inline_to_text(&l.children)),
            _ => {}
        }
    }
    s
}

pub fn slugify(s: &str) -> String {
    let mut out = String::new();
    let mut last_dash = true;
    for c in s.chars() {
        if c.is_alphanumeric() {
            out.push(c.to_ascii_lowercase());
            last_dash = false;
        } else if !last_dash {
            out.push('-');
            last_dash = true;
        }
    }
    while out.ends_with('-') { out.pop(); }
    out
}

pub fn build_toc(root: &Node) -> Option<String> {
    let mut entries: Vec<(u8, String, String)> = Vec::new();
    collect_h2_headings(root, &mut entries);
    if entries.iter().filter(|(d, _, _)| *d == 2).count() < 2 {
        return None;
    }
    let mut s = String::from("<nav class=\"toc\" aria-label=\"contents\"><ul>");
    for (depth, text, slug) in &entries {
        if *depth == 2 {
            s.push_str(&format!("<li><a href=\"#{slug}\">{}</a></li>", html_escape(text)));
        }
    }
    s.push_str("</ul></nav>");
    Some(s)
}

fn collect_h2_headings(n: &Node, out: &mut Vec<(u8, String, String)>) {
    if let Node::Heading(h) = n {
        let text = inline_to_text(&h.children);
        let slug = slugify(&text);
        out.push((h.depth, text, slug));
    }
    if let Some(children) = node_children(n) {
        for c in children { collect_h2_headings(c, out); }
    }
}

fn node_children(n: &Node) -> Option<&[Node]> {
    match n {
        Node::Root(r) => Some(&r.children),
        Node::Blockquote(b) => Some(&b.children),
        Node::List(l) => Some(&l.children),
        Node::ListItem(l) => Some(&l.children),
        _ => None,
    }
}

fn render_inline(n: &Node, out: &mut String) -> anyhow::Result<()> {
    match n {
        Node::Text(t) => out.push_str(&html_escape(&t.value)),
        Node::InlineCode(c) => {
            out.push_str("<code>");
            out.push_str(&html_escape(&c.value));
            out.push_str("</code>");
        }
        Node::Strong(s) => {
            out.push_str("<strong>");
            for c in &s.children { render_inline(c, out)?; }
            out.push_str("</strong>");
        }
        Node::Emphasis(e) => {
            out.push_str("<em>");
            for c in &e.children { render_inline(c, out)?; }
            out.push_str("</em>");
        }
        Node::Link(l) => {
            out.push_str(&format!("<a href=\"{}\">", html_escape(&l.url)));
            for c in &l.children { render_inline(c, out)?; }
            out.push_str("</a>");
        }
        Node::Break(_) => out.push_str("<br/>"),
        // Inline-level fallthrough: silently skip unknown
        _ => {}
    }
    Ok(())
}

pub fn html_escape(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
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

pub fn assemble_with_toc(title: &str, toc: &str, body: &str, css: &str) -> String {
    if toc.is_empty() {
        return assemble_html(title, body, css);
    }
    format!(
        r#"<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8" />
  <meta name="viewport" content="width=device-width, initial-scale=1" />
  <title>{title}</title>
  <style>{css}</style>
</head>
<body class="has-toc">
  <aside class="toc-rail">{toc}</aside>
  <main class="glyph-doc">
    {body}
  </main>
</body>
</html>
"#
    )
}
