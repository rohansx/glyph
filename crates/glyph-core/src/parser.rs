use anyhow::Result;
use markdown::{to_mdast, ParseOptions};

pub use markdown::mdast::Node;

pub struct Document {
    pub root: Node,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Callout {
    pub kind: String,
    pub first_line_rest: String,
}

pub fn parse_markdown(src: &str) -> Result<Document> {
    let mut options = ParseOptions::gfm();
    options.constructs.frontmatter = true;
    let root = to_mdast(src, &options).map_err(|e| anyhow::anyhow!("{}", e))?;
    Ok(Document { root })
}

impl Document {
    pub fn children(&self) -> &[Node] {
        match &self.root {
            Node::Root(r) => &r.children,
            _ => &[],
        }
    }

    pub fn find_visual_refs(&self) -> Vec<String> {
        let mut out = Vec::new();
        walk(&self.root, &mut |node| {
            if let Some((kind, rest)) = detect_admonition(node) {
                if kind == "visual" {
                    if let Some(name) = rest.split_whitespace().next() {
                        out.push(name.to_string());
                    }
                }
            }
        });
        out
    }

    pub fn find_callouts(&self) -> Vec<Callout> {
        let mut out = Vec::new();
        walk(&self.root, &mut |node| {
            if let Some((kind, rest)) = detect_admonition(node) {
                // Treat 'visual' separately — those are not callouts.
                if kind != "visual" {
                    out.push(Callout {
                        kind,
                        first_line_rest: rest,
                    });
                }
            }
        });
        out
    }
}

fn walk(node: &Node, f: &mut dyn FnMut(&Node)) {
    f(node);
    if let Some(children) = node_children(node) {
        for child in children {
            walk(child, f);
        }
    }
}

fn node_children(n: &Node) -> Option<&[Node]> {
    match n {
        Node::Root(r) => Some(&r.children),
        Node::Blockquote(b) => Some(&b.children),
        Node::List(l) => Some(&l.children),
        Node::ListItem(l) => Some(&l.children),
        Node::Paragraph(p) => Some(&p.children),
        Node::Heading(h) => Some(&h.children),
        Node::Strong(s) => Some(&s.children),
        Node::Emphasis(e) => Some(&e.children),
        Node::Link(l) => Some(&l.children),
        _ => None,
    }
}

fn detect_admonition(node: &Node) -> Option<(String, String)> {
    let block = match node {
        Node::Blockquote(b) => b,
        _ => return None,
    };
    let first = block.children.first()?;
    let para_text = paragraph_text(first)?;
    let trimmed = para_text.trim_start();
    let bracket = trimmed.strip_prefix("[!")?;
    let close = bracket.find(']')?;
    let kind = bracket[..close].to_lowercase();
    let rest = bracket[close + 1..].trim_start().to_string();
    Some((kind, rest))
}

fn paragraph_text(n: &Node) -> Option<String> {
    match n {
        Node::Paragraph(p) => Some(
            p.children
                .iter()
                .filter_map(|c| match c {
                    Node::Text(t) => Some(t.value.clone()),
                    _ => None,
                })
                .collect::<Vec<_>>()
                .join(""),
        ),
        _ => None,
    }
}
