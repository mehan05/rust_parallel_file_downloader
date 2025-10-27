 mod utils;
 mod merger;
  use indicatif::ProgressBar;
use merger::*;
 use reqwest::blocking::Client;
use utils::*;
 use std::time::Instant;
use std::{io::Write, time::Duration};
 use std::fs::File;
 use std::thread;
 use std::sync::mpsc;
 use anyhow::{ Result};

fn main() ->Result<()>{
    let url= "https://nbg1-speed.hetzner.com/100MB.bin";
    let parts = 4;
    let mut  thread_handle = Vec::new();
    let progress_bar = ProgressBar::new(parts);

    progress_bar.set_style(
    indicatif::ProgressStyle::default_bar()
        .template("{msg} [{bar:40.green/white}] {pos}/{len} parts done")
        .unwrap()
        .progress_chars("=>-"),
    );
    progress_bar.set_message("Downloading...");

    let total_size = get_file_size(url)?;
    let ranges = calculate_ranges(total_size, parts);

    let (tx,sx) = mpsc::channel();

    for (i,(start,end)) in ranges.into_iter().enumerate(){
        let tx = tx.clone();
        let url = url.to_string();
        let client = Client::new();

        let handle = thread::spawn(move||{
            let start_time = Instant::now();
            let thread_id = thread::current().id();

            println!("Thread_id :{:?} -- Downloading Part:{} --  Thread_start_time:{:?}",thread_id,i,start_time.elapsed());

            let res = client.get(url).header("Range", format!("bytes={}-{}",start,end)).send();

            match res{
                Ok(mut r)=>{
                    let mut buffer = Vec::new();
                    r.copy_to(&mut buffer).unwrap();
                    let mut file = File::create(format!("part-{}.bin",i)).unwrap();
                    file.write_all(&buffer).unwrap();
                    tx.send(format!("part-{} is done",i)).unwrap();
                }
                Err(e)=>{
                    tx.send(format!("Part {} failed: {}", i, e)).unwrap();
                }   
            }
        });
    
        thread_handle.push(handle);
        
    }
    // Receive updates
    for msg in sx.iter().take(parts as usize) {
        progress_bar.inc(1);
        println!("{}", msg);
    }
    
    for handle in thread_handle{
        handle.join().unwrap();
    }

progress_bar.finish_with_message("Download complete");

    println!("mergin files");

    file_merger("final_file.bin", parts);
    print!("Files Merged");

    Ok(())
}
