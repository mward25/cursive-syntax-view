use cursive::{Cursive, CursiveExt, view::Resizable, views::TextView};
use cursive_syntax_view::BatView;

fn main() {
    println!("Hello, world!");
    let mut siv = Cursive::new();

    // siv.add_layer(TextView::new("Hello World!\nPress q to quit."));
    siv.add_layer(BatView::new("# Testing markdown

 - List of bullets!
 - Another bullet

**This is bold**
*And this is italic*
And **Now! *some* bold and *italic* text!**".to_owned(), "md".to_string(), None));

    siv.add_global_callback('q', |s| s.quit());

    siv.run();
}
