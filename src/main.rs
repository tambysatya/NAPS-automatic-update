use std::io;
use std::cmp::Ordering;
use std::collections::HashMap;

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
    fn copy(&self) -> Self {
        ConfigHash {
            drv : self.drv.clone(),
            out : self.out.clone(),
        }
    }
}


#[derive(Debug)]
enum Status {
    Running (ConfigHash),
    Pending (ConfigHash, ConfigHash),
    Commit (ConfigHash),
    Failed (ConfigHash, ConfigHash),
}


#[derive(Debug)]
enum Command {
    Idle,
    SwitchTo (ConfigHash),
    Commit (ConfigHash),
}

#[derive(Debug)]
enum VMMessage {
    Ping (Status),
    Ack (Command, Status),
}

#[derive(Debug)]
struct Manifest {
    version : ConfigHash,
    vms : HashMap <String, ConfigHash>,
}

fn main() {
    let hash = ConfigHash {
            drv: String::from("test.drv"),
            out: String::from("test.out")
        };
    let status = Status::Running (hash.copy());
    let manifest = Manifest {
            version : hash.copy(),
            vms : HashMap::from([
                (String::from("vmA"), hash.copy())
            ]),
    };
    println!("status = {status:?}");
    println!("manifest = {manifest:?}");
}
