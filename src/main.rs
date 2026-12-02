use std::{collections::HashMap, fmt::{Display, Formatter}, fs::File, io::Read, path::Path};
use anyhow::{Context, Result, anyhow};
use itertools::Itertools;
use nom::{Finish, Parser};
use nom_supreme::error::ErrorTree;

use crate::{error::convert_error, parsers::{lay::LayData, mvl::MvlData}};

mod parsers;
mod error;

trait CharFormat: Sized{
    fn extension() -> &'static str;
    fn parser<'input>() -> impl Parser<&'input [u8], Self, ErrorTree<&'input [u8]>>;
    fn count_eyes(&self) -> usize;
}

fn main() -> Result<()> {
    let [_, mvl_path, lay_path]: [String; 3] = std::env::args()
        .collect_array()
        .context("Expected 2 arguments: <mvl_dir> <lay_dir>")?;

    let mvl_dir = Path::new(&mvl_path);
    let lay_dir = Path::new(&lay_path);

    let mvl_summary: Summary = process_dir::<MvlData>(mvl_dir)?;
    let lay_summary = process_dir::<LayData>(lay_dir)?;

    println!("Mvl:\n{mvl_summary}");
    println!();
    println!("Lay:\n{lay_summary}");

    Ok(())
}

struct Summary {
    eye_counts: HashMap<usize, usize>
}

fn process_dir<T>(path: &Path) -> Result<Summary> where
    T: CharFormat
{
    let dir = path.read_dir()?;

    let data: Box<[T]> = dir.filter_map(|entry| match entry {
        Ok(entry) if entry.file_name().to_str().is_some_and(|s| s.ends_with(T::extension())) => {
            Some(entry)
        },
        _ => None
    }).map(|file| {
        let mut buffer = Vec::new();
        let mut file = File::open(file.path())?;
        file.read_to_end(&mut buffer)?;

        let (_, data) = T::parser().parse(&buffer)
            .finish()
            .map_err(|err| anyhow!(convert_error(&buffer, err)))?;

        anyhow::Ok(data)
    }).try_collect()?;

    let eye_counts = data.iter()
        .map(|file| file.count_eyes())
        .counts();

    Ok(Summary { eye_counts })
}

impl Display for Summary {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        let counts = self.eye_counts.iter().sorted_by_key(|&(key, _)| key);

        for (key, value) in counts {
            writeln!(f, "{key} eye states: {value}x")?;
        }

        Ok(())
    }
}