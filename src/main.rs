use std::io;
use std::cmp::Ordering;
use std::collections::HashMap;
use serde::{Deserialize, Serialize};

#[derive(Debug, Copy, Serialize, Deserialize)]
struct ConfigHash {
    drv : String,
    out : String,
}
impl ConfigHash{
    fn new (drv : String, out: String) -> ConfigHash {
        ConfigHash {
             drv,
             out
        }
    }
    fn copy(&self) -> Self {
        ConfigHash {
            drv : self.drv.clone(),
            out : self.out.clone(),
        }
    }
}


#[derive(Debug, Serialize, Deserialize)]
enum Status {
    Running (ConfigHash),
    Pending (ConfigHash, ConfigHash),
    Commit (ConfigHash),
    Failed (ConfigHash, ConfigHash),
}


#[derive(Debug, Serialize, Deserialize)]
enum Command {
    Idle,
    SwitchTo (ConfigHash),
    Commit (ConfigHash),
}

#[derive(Debug, Serialize, Deserialize)]
enum VMMessage {
    Ping (Status),
    Ack (Command, Status),
}

#[derive(Debug, Serialize, Deserialize)]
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
    
    let manifest_json = serde_json::to_string(&manifest).unwrap();
    println!("manifest = {manifest_json}");
}
