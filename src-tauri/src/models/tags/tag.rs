use chrono::{DateTime, Utc};
use hex;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::models::common::BaseInformation;
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Tag {
    //书籍系列+书籍标签 
    pub base_information:BaseInformation,
}
impl Tag {
    pub fn new(name:String) -> Self{
        Self{
            base_information: BaseInformation::new(name)
        }
    }

    ///改变名字
    pub fn change_name(&mut self,name:String){
        self.base_information.change_name(name);
    }
  }

#[cfg(test)]
mod tests{
    use super::*;
    
    #[test]
    fn test_tags_new() {
        let tags = Tag::new("科幻".to_string());
        
        assert_eq!(tags.base_information.id, 0);
        assert_eq!(tags.base_information.name, "科幻");
    }
}

