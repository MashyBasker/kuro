use anyhow::Result;
use gray_matter::{Matter, Pod, engine::YAML};
use std::{fs, path::Path};

use crate::types::Frontmatter;

pub fn show_help() {
    println!("\n kuro {}", env!("CARGO_PKG_VERSION"));
    println!();
    println!(" USAGE:");
    println!("     kuro <COMMAND> [OPTIONS]");
    println!();
    println!(" COMMANDS:");
    println!("     init [PATH]       Create a new site (default: current directory)");
    println!("     build [PATH]      Build the site (default: current directory)");
    println!("     serve [PATH]      Serve the site locally (default: current directory)");
    println!("     new <NAME>        Create a new page");
    println!();
    println!(" OPTIONS:");
    println!("     --post            Create as a blog post (used with `new`)");
    println!("     -h, --help        Print this help message");
    println!();
    println!(" EXAMPLES:");
    println!("     kuro init                  Create a new site in the current directory");
    println!("     kuro init my-site          Create a new site in ./my-site");
    println!("     kuro build                 Build the site");
    println!("     kuro new about             Create a new page called 'about'");
    println!("     kuro new my-post --post    Create a new blog post\n");
}

pub fn copy_dir(src: &Path, dest: &Path) -> Result<()> {
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let path = entry.path();
        let target = dest.join(entry.file_name());

        if path.is_dir() {
            fs::create_dir_all(&target)?;
            copy_dir(&path, &target)?;
        } else {
            fs::copy(&path, &target)?;
        }
    }
    Ok(())
}

pub fn md_to_html(input: &str) -> String {
    use comrak::{Options, markdown_to_html};

    let mut options = Options::default();

    options.extension.table = true;
    options.extension.autolink = true;
    options.extension.strikethrough = true;
    options.extension.tasklist = true;
    options.extension.footnotes = true;
    options.extension.subtext = true;
    options.extension.subscript = true;
    options.extension.header_ids = Some("".to_string());
    options.parse.smart = true;

    markdown_to_html(input, &options)
}

pub fn format_card_date(date: &str) -> String {
    const MONTHS: [&str; 12] = ["JAN","FEB","MAR","APR","MAY","JUN","JUL","AUG","SEP","OCT","NOV","DEC"];
    let parts: Vec<&str> = date.split('-').collect();
    if let [year, month, day] = parts.as_slice() {
        if let (Ok(m), Ok(d)) = (month.parse::<usize>(), day.parse::<u32>()) {
            if m >= 1 && m <= 12 {
                return format!("{} {} {}", d, MONTHS[m - 1], year);
            }
        }
    }
    date.to_string()
}

pub fn parse_content(input: &str) -> Result<(Option<Frontmatter>, String)> {
    let matter = Matter::<YAML>::new();

    let result = matter.parse(input)?;

    let data = result
        .data
        .and_then(|d: Pod| d.deserialize::<Frontmatter>().ok());

    Ok((data, result.content))
}


