use std::cmp::min;

use cursive::{Rect, View, XY, theme::ColorStyle};
use syntect::{
    easy::HighlightLines,
    highlighting::{Style, ThemeSet},
    parsing::SyntaxSet,
};

pub struct SyntaxView {
    text: String,
    extension: String,
    theme: String,
}

impl SyntaxView {
    /// Creates a new SyntaxView
    ///
    /// * `text`: Text to display
    /// * `extension`: File extension, determines how the text will be highlighted
    /// * `theme`: Theme. Pass None for default (base16-ocean.dark)
    pub fn new(text: String, extension: String, theme: Option<String>) -> SyntaxView {
        let theme = theme.unwrap_or("base16-ocean.dark".into());
        SyntaxView {
            text: text,
            extension: extension,
            theme: theme,
        }
    }
}

fn syntect_color_to_cursive_color(
    in_color: &syntect::highlighting::Color,
) -> cursive::style::Color {
    cursive::style::Color::Rgb(in_color.r, in_color.g, in_color.b)
}
fn syntect_color_to_cursive_color_type(
    in_color: &syntect::highlighting::Color,
) -> cursive::style::ColorType {
    cursive::style::ColorType::Color(syntect_color_to_cursive_color(in_color))
}

fn longest_line(text: &str) -> usize {
    let mut largest_line_len = 0;
    for line in text.lines() {
        if line.len() > largest_line_len {
            largest_line_len = line.len();
        }
    }
    largest_line_len
}

fn syntect_style_to_cursive_colorstyle(style: Style) -> ColorStyle {
    ColorStyle {
        front: syntect_color_to_cursive_color_type(&style.foreground),
        back: syntect_color_to_cursive_color_type(&style.background),
    }
}

impl View for SyntaxView {
    fn draw(&self, printer: &cursive::Printer) {
        let ps = SyntaxSet::load_defaults_newlines();
        let ts = ThemeSet::load_defaults();

        let largest_line_len = longest_line(&self.text);

        let syntax = ps.find_syntax_by_extension(&self.extension).unwrap();
        let theme = &ts.themes[&self.theme];
        let mut h = HighlightLines::new(syntax, theme);
        let background_style = h.highlight_line(" ", &ps);
        printer.with_color(
            syntect_style_to_cursive_colorstyle(background_style.unwrap()[0].0),
            |printer| {
                printer.print_rect(
                    Rect::from_corners(
                        XY::new(0, 0),
                        XY::new(printer.output_size.x, printer.output_size.y),
                    ),
                    " ",
                );
            },
        );

        for (i, line) in self.text.lines().enumerate() {
            let ranges: Vec<(Style, &str)> = h.highlight_line(line, &ps).unwrap();
            let mut j = 0;
            for (style, hi_line) in ranges {
                let hi_line = hi_line.trim_end_matches("\n");
                let style = syntect_style_to_cursive_colorstyle(style);
                printer.with_color(style, |p| {
                    p.print(XY::new(j, i), hi_line);
                    for k in (j + hi_line.len())..largest_line_len {
                        p.print(XY::new(k, i), " ");
                    }
                });
                j += hi_line.len();
            }
        }
    }
    fn required_size(&mut self, constraint: cursive::Vec2) -> cursive::Vec2 {
        XY::new(
            min(constraint.x, longest_line(&self.text)),
            min(constraint.y, self.text.lines().count()),
        )
    }
}
