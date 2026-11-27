use std::{fs::File, io::Read};
use anyhow::{anyhow, Result};
use nom::Finish;

use crate::{error::convert_error, parsers::{lay::LayData, mvl::MvlData}};

mod parsers;
mod error;

fn main() -> Result<()> {
    //let mut file = File::open("E:\\Programming\\cpp\\impacto-dev\\resources\\extracted\\cclcc\\chara\\ARI_ALA_.mvl")?;
    let mut file = File::open("E:\\Programming\\cpp\\impacto-dev\\resources\\extracted\\cc\\chara\\ARI_ALA_.lay")?;

    let mut buffer = Vec::new();
    file.read_to_end(&mut buffer)?;
    let buffer = buffer.into_boxed_slice();

    //let (_, data) = MvlData::parse(&buffer)
    let (_, data) = LayData::parse(&buffer)
        .finish()
        .map_err(|err| anyhow!(convert_error(&buffer, err)))?;

    println!("{data}");

    Ok(())
}
