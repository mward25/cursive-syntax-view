use cursive::{Rect, View, XY, theme::ColorStyle};
use syntect::{
    easy::HighlightLines,
    highlighting::{Style, ThemeSet},
    parsing::SyntaxSet,
};

pub struct SyntaxView {
    text: String,
    // extension: String,
    // theme: String,
    // ps: SyntaxSet,
    // ts: ThemeSet,
    largest_line: usize,
    lines: Vec<Vec<(Style, String)>>,
    background_style: Style 
}

impl SyntaxView {
    /// Creates a new SyntaxView
    ///
    /// * `text`: Text to display
    /// * `extension`: File extension, determines how the text will be highlighted
    /// * `theme`: Theme. Pass None for default (base16-ocean.dark)
    pub fn new(text: String, extension: String, theme: Option<String>) -> SyntaxView {
        let ps = SyntaxSet::load_defaults_newlines();
        let ts = ThemeSet::load_defaults();
        let theme = theme.unwrap_or("base16-ocean.dark".into());

        let syntax: &syntect::parsing::SyntaxReference = ps.find_syntax_by_extension(&extension).unwrap();
        let hi_theme: &syntect::highlighting::Theme = &ts.themes[&theme];
        let mut h = HighlightLines::new(syntax, hi_theme);

        let mut lines: Vec<Vec<(Style, String)>> = Vec::new();
        for line in text.lines() {
            let hi_line: Vec<(Style, &str)> = h.highlight_line(line, &ps).unwrap();
            let mut final_hi:  Vec<(Style, String)> = vec![];
            for line in hi_line {
                final_hi.push((line.0, line.1.to_string()));
            }
            lines.push(final_hi);
        }
        let background_style = h.highlight_line(" ", &ps).unwrap()[0].0;
        let largest_line = longest_line(&text);
        SyntaxView {
            text,
            // extension,
            // theme: theme,
            // ps,
            // ts,
            largest_line,
            lines,
            background_style: background_style,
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
        printer.with_color(
            syntect_style_to_cursive_colorstyle(self.background_style),
            |printer| {
                printer.print_rect(
                    Rect::from_corners(
                        XY::new(0, 0),
                        // Just draw a huge rect!
                        XY::new(1_000_000, 1_000_000),
                    ),
                    " ",
                );
            },
        );

        for (i, ranges) in self.lines.iter().enumerate() {
            let mut j = 0;
            for (style, hi_line) in ranges {
                let hi_line = hi_line.trim_end_matches("\n");
                let style = syntect_style_to_cursive_colorstyle(*style);
                printer.with_color(style, |p| {
                    p.print(XY::new(j, i), hi_line);
                });
                j += hi_line.len();
            }
        }
    }
    fn required_size(&mut self, _constraint: cursive::Vec2) -> cursive::Vec2 {
        XY::new(longest_line(&self.text), self.text.lines().count())
    }
}
