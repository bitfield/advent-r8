use anyhow::Result;

use std::{
    fs::File,
    io::{BufRead as _, BufReader, BufWriter, Write as _},
};

fn main() -> Result<()> {
    let input = BufReader::new(File::open("input.decimal")?).lines();
    let mut output = BufWriter::new(File::create("input.r8asm")?);
    let mut data: Vec<u16> = Vec::new();
    for line in input {
        data.push(line?.parse()?);
    }
    write!(
        output,
        "HOWMANY:\n    data {:#06X}\nDATA:\n    data ",
        data.len()
    )?;
    for num in data {
        write!(output, "{:#06X}, ", num)?;
    }
    writeln!(output)?;
    Ok(())
}
