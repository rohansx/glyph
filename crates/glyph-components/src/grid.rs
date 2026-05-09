use crate::Component;
use anyhow::Result;
use glyph_core::Visual;
use minijinja::{context, Environment};

const TPL: &str = r#"<section class="visual visual-grid" data-visual="{{ name }}" style="--cols:{{ cols }}">
{% for card in cards %}<article class="card">
<header>
<span class="card-title">{{ card.title }}</span>
{% if card.badge %}<span class="badge badge-{{ card.badge | lower | replace(' ', '-') }}">{{ card.badge }}</span>{% endif %}
</header>
<p>{{ card.body }}</p>
</article>
{% endfor %}</section>"#;

pub struct Grid;
impl Component for Grid {
    fn render(&self, name: &str, visual: &Visual) -> Result<String> {
        let g = match visual {
            Visual::Grid(g) => g,
            _ => anyhow::bail!("not a grid"),
        };
        let mut env = Environment::new();
        env.add_template("grid", TPL)?;
        let tpl = env.get_template("grid")?;
        let cards: Vec<_> = g
            .cards
            .iter()
            .map(|c| {
                context! {
                    title => c.title,
                    badge => c.badge,
                    body => c.body,
                }
            })
            .collect();
        Ok(tpl.render(context! { name, cols => g.cols, cards => cards })?)
    }
}
