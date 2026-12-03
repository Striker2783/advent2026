mod one;
mod two;
mod three;

use std::{path::Path, process::exit};

const FNS: &[fn(&Path)] = &[one::run, two::run, three::run];

pub fn run(n: u32, f: &Path) {
    let i = (n - 1) as usize;
    if i >= FNS.len() {
        eprintln!("Invalid day");
        exit(0);
    } else {
        FNS[i](f);
    }
}
