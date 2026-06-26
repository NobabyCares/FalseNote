use std::collections::HashMap;
use std::hash::Hash;
use std::time::{Duration,Instant};
struct LruEntry<V>{
    value:V,
    last_access: Instant
}

pub struct LruCache<K,V>{
    store: HashMap<K,LruEntry<V>>,
    max_size: usize,
    ttl: Duration
}

impl<K,V> LruCache<K,V>
where
    K: Hash + Eq + Clone,
{
    pub fn new(max_size: usize, ttl_secs:u64) -> Self{
        Self{
           store: HashMap::new(),
           max_size,
            ttl: Duration::from_secs(ttl_secs),
        }
    }
//插入
pub fn insert(&mut self, key:K, value:V){
    if self.store.contains_key(&key){
        self.store.remove(&key);
    }
    
    while self.store.len() >= self.max_size{
        self.evict_lru();
    }
    let entry = LruEntry{
        value,
        last_access: Instant::now(),
    };
    self.store.insert(key,entry);
}
    /// 查询缓存
    pub fn get(&mut self, key: &K) -> Option<&V> {
        // 先检查是否过期，避免在持有引用时移除
        let expired = if let Some(entry) = self.store.get(key) {
            self.ttl > Duration::ZERO && entry.last_access.elapsed() > self.ttl
        } else {
            false
        };

        if expired {
            self.store.remove(key);
            return None;
        }

        // 获取可变引用并更新访问时间
        let entry = self.store.get_mut(key)?;
        entry.last_access = Instant::now();
        Some(&entry.value)
    }
///清空
pub fn clear(&mut self){
    self.store.clear();
}
///获取长度
pub fn len(&self)->usize{
    self.store.len()
}
///时间删除
fn evict_lru(&mut self){
    let oldest_key = self.store.iter()
        .min_by_key(|(_,entry)| entry.last_access)
        .map(|(k,_)| k.clone());
    if let Some(key) = oldest_key{
        self.store.remove(&key);
    }
}
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::thread::sleep;
    use std::time::Duration;

    #[test]
    fn test_new() {
        let cache: LruCache<u32, String> = LruCache::new(100, 3600);
        assert_eq!(cache.len(), 0);
    }

    #[test]
    fn test_insert_and_len() {
        let mut cache = LruCache::new(10, 3600);
        
        cache.insert(1, "one".to_string());
        cache.insert(2, "two".to_string());
        cache.insert(3, "three".to_string());
        
        assert_eq!(cache.len(), 3);
    }

    #[test]
    fn test_get() {
        let mut cache = LruCache::new(10, 3600);
        
        cache.insert(1, "one".to_string());
        
        let value = cache.get(&1);
        assert_eq!(value, Some(&"one".to_string()));
        
        let not_found = cache.get(&999);
        assert_eq!(not_found, None);
    }

    #[test]
    fn test_clear() {
        let mut cache = LruCache::new(10, 3600);
        
        cache.insert(1, "one".to_string());
        cache.insert(2, "two".to_string());
        assert_eq!(cache.len(), 2);
        
        cache.clear();
        assert_eq!(cache.len(), 0);
        assert!(cache.get(&1).is_none());
    }

    #[test]
    fn test_max_size_eviction() {
        let mut cache = LruCache::new(2, 3600);
        
        cache.insert(1, "one".to_string());
        cache.insert(2, "two".to_string());
        assert_eq!(cache.len(), 2);
        
        // 访问 key 1，让它变热
        cache.get(&1);
        
        // 插入第 3 条，应该淘汰最旧的 key 2
        cache.insert(3, "three".to_string());
        
        assert_eq!(cache.len(), 2);
        assert!(cache.get(&1).is_some());  // 1 还在
        assert!(cache.get(&2).is_none());  // 2 被淘汰
        assert!(cache.get(&3).is_some());  // 3 存在
    }

    #[test]
    fn test_ttl_expiry() {
        let mut cache = LruCache::new(10, 1);  // 1 秒过期
        
        cache.insert(1, "test".to_string());
        assert_eq!(cache.get(&1), Some(&"test".to_string()));
        
        // 等待 2 秒
        sleep(Duration::from_secs(2));
        
        assert_eq!(cache.get(&1), None);
    }

    #[test]
    fn test_insert_update() {
        let mut cache = LruCache::new(10, 3600);
        
        cache.insert(1, "first".to_string());
        assert_eq!(cache.get(&1), Some(&"first".to_string()));
        
        // 更新同一个 key
        cache.insert(1, "second".to_string());
        assert_eq!(cache.get(&1), Some(&"second".to_string()));
        assert_eq!(cache.len(), 1);  // 长度不变
    }
}
