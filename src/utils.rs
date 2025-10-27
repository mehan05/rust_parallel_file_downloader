use anyhow::{  Result};
use reqwest::blocking::Client;


pub fn get_file_size(url:&str)->Result<u64>{
    println!("Getting File size");
      let client = Client::new();
      let response = client.get(url).send();
      match  response {
            Ok(response)=>{
                let length = response.headers().get("content-length")
                .ok_or_else(|| anyhow::anyhow!("Cannot get length"))?
                .to_str()?.parse::<u64>()?;
                Ok(length)
            }
            Err(e)=>{
                println!("faled to fetch file size {:?}",e);
                Err(e.into())
            }
      }
}


pub fn calculate_ranges(total_size:u64,parts:u64)->Vec<(u64,u64)>{
    println!("calculating ranges");
    let chunk = total_size/parts;
    let mut range  = vec![];
    for i in 0..parts{
        let start = i*chunk;
        let end  = if i==parts-1{
            total_size-1
        }
        else{
            (i+1)*chunk-1
        };
        range.push((start,end));
    }

    range
}