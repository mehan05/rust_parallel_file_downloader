use std::fs::{File, OpenOptions};
use std::io::{Write,Read};
use anyhow::Result;
pub fn file_merger(filename:&str, parts:u64)->Result<()>{
    let mut file = OpenOptions::new().create(true).write(true).open(filename)?;

    for i in 0..parts{
        let filename = format!("prart-{}.bin",i);
        let mut  buffer = Vec::new();
        let mut infile = File::open(&filename)?;
        infile.read_to_end(&mut buffer)?;
        file.write_all(&buffer)?;
    }

    Ok(())

}