pub(crate) mod boyer_moore;
use std::fs;
use std::env::current_dir;
use std::time::Instant;

use csv::{Writer, WriterBuilder};

fn test_perfomance<T>(search_mask_fn: T, count_iters: usize) -> f32 
where T: Fn(&str, &str) -> Option<usize> {
    let root = current_dir().unwrap();
    let file = root.join("harry_potter.txt");
    let buf = fs::read(file).unwrap();
    let text = String::from_utf8_lossy(buf.as_ref()).into_owned();
    let mask = "backed";
    let mut time_res = Vec::with_capacity(count_iters);
    for _ in 0..count_iters {
        let start = Instant::now();
        let _ = search_mask_fn(&text, mask);
        time_res.push(start.elapsed().as_millis());
    }
    let mean_time = (time_res.iter().sum::<u128>() as f32) / (count_iters as f32);
    mean_time
}

fn write_time<F>(wtr: &mut Writer<fs::File>, fname: &str, search_fn: F) 
where F: Fn(&str, &str) -> Option<usize> {
    println!("start measuring {fname}");
    let t1 = test_perfomance(&search_fn, 10);
    let t2 = test_perfomance(&search_fn, 100);
    let t3 = test_perfomance(search_fn, 1000);
    let _ = wtr.write_record(&[fname.to_string(), t1.to_string(), t2.to_string(), t3.to_string()]);
}

fn main() -> Result<(), Box<dyn std::error::Error>>{
    let root = current_dir().unwrap();
    let path = root.join("time_measurement.csv");
    let mut wtr = WriterBuilder::new().delimiter(b';').from_path(path)?;
    wtr.write_record(&["Имя метода", "среднее время за 10 раз, мс", "среднее время за 100 раз, мс", "среднее время за 1000 раз, мс"])?;
    write_time(&mut wtr, "search_full_scan", boyer_moore::search_full_scan);
    write_time(&mut wtr,"search_bmh_suffix", boyer_moore::search_bmh_suffix);
    write_time(&mut wtr,"search_bmh_prefix", boyer_moore::search_bmh_prefix);
    write_time(&mut wtr,"search_bmh", boyer_moore::search_bmh);
    Ok(())
}
