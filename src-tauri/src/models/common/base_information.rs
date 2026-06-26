

use serde::{Deserialize, Serialize};
#[derive(Debug,Clone,Deserialize,Serialize)]
pub struct BaseInformation{
    pub id:u32,
    pub name: String,
}

impl BaseInformation{
    pub fn new(name:String) -> Self{
        Self{
            id: 0,
            name: name
        }
    }

    ///改变名字
    pub fn change_name(&mut self, name:String){
        self.name = name;
    }
}
