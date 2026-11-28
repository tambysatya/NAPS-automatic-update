use std::io;
use std::cmp::Ordering;
use rand::prelude::*;

#[derive(Debug)]
struct ConfigHash {
    drv : String,
    out : String,
}
impl ConfigHash{
    fn new (drv : &str, out: &str) -> ConfigHash {
        ConfigHash {
             drv: drv.to_string(), 
             out: out.to_string()
        }
    }
}

fn main() {
    let hash = ConfigHash {
            drv: String::from("test.drv"),
            out: String::from("test.out")
        };
     dbg!(hash);
}
