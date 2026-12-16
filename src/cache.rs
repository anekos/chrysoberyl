
use std::clone::Clone;
use std::cmp::Eq;
use std::hash::Hash;
use std::num::NonZeroUsize;
use std::sync::{Arc, Mutex};

use lru::LruCache;



/// `None` means the limit is 0: nothing is cached.
type Entries<K, V> = Option<LruCache<K, V>>;

fn new_entries<K: Hash + Eq, V>(limit: usize) -> Entries<K, V> {
    NonZeroUsize::new(limit).map(LruCache::new)
}


#[derive(Clone)]
pub struct Cache<K: Hash + Eq, V> {
    entries: Arc<Mutex<Entries<K, V>>>
}


impl<K, V> Cache<K, V> where K: Hash + Eq + Clone, V: Clone {
    pub fn new(limit: usize) -> Cache<K, V> {
        Cache {
            entries: Arc::new(Mutex::new(new_entries(limit)))
        }
    }

    pub fn each<F>(&self, mut block: F) where F: FnMut(&V) {
        let entries = self.entries.lock().unwrap();
        for (_, entry) in entries.iter().flatten() {
            block(entry)
        }
    }

    pub fn each_mut<F>(&mut self, block: F) where F: Fn(&mut V) {
        let mut entries = self.entries.lock().unwrap();
        for (_, entry) in entries.iter_mut().flat_map(LruCache::iter_mut) {
            block(entry)
        }
    }

    pub fn update_limit(&mut self, limit: usize) {
        let mut entries = self.entries.lock().unwrap();
        match (entries.as_mut(), NonZeroUsize::new(limit)) {
            (Some(entries), Some(limit)) => entries.resize(limit),
            (_, limit) => *entries = limit.map(LruCache::new),
        }
    }

    pub fn clear(&mut self) {
        let mut entries = self.entries.lock().unwrap();
        if let Some(entries) = entries.as_mut() {
            entries.clear();
        }
    }

    pub fn clear_entry(&mut self, key: &K) -> bool {
        let mut entries = self.entries.lock().unwrap();
        entries.as_mut().and_then(|it| it.pop(key)).is_some()
    }

    pub fn push(&mut self, key: K, value: V) {
        let mut entries = self.entries.lock().unwrap();
        if let Some(entries) = entries.as_mut() {
            entries.put(key, value);
        }
    }

    #[allow(dead_code)]
    pub fn get(&self, key: &K) -> Option<V> {
        let mut entries = self.entries.lock().unwrap();
        entries.as_mut()?.get_mut(key).cloned()
    }

    pub fn get_or_update<F>(&self, key: K, updater: F) -> V
    where F: FnOnce(&K) -> V {
        let mut entries = self.entries.lock().unwrap();
        if let Some(found) = entries.as_mut().and_then(|it| it.get_mut(&key)) {
            return found.clone()
        }
        let new = updater(&key);
        if let Some(entries) = entries.as_mut() {
            entries.put(key, new.clone());
        }
        new
    }

    pub fn contains(&self, key: &K) -> bool {
        let entries = self.entries.lock().unwrap();
        entries.as_ref().is_some_and(|it| it.contains(key))
    }

    pub fn len(&self) -> usize {
        let entries = self.entries.lock().unwrap();
        entries.as_ref().map_or(0, LruCache::len)
    }
}


#[cfg(test)]
mod tests {
    use super::Cache;

    #[test]
    fn test_limit() {
        let mut cache: Cache<u8, u8> = Cache::new(2);
        cache.push(1, 1);
        cache.push(2, 2);
        cache.push(3, 3);
        assert_eq!(cache.len(), 2);
        assert!(!cache.contains(&1));

        cache.update_limit(1);
        assert_eq!(cache.len(), 1);
        assert_eq!(cache.get(&3), Some(3));

        cache.update_limit(0);
        cache.push(4, 4);
        assert_eq!(cache.len(), 0);
        assert_eq!(cache.get_or_update(5, |_| 5), 5);
        assert!(!cache.contains(&5));

        cache.update_limit(2);
        cache.push(6, 6);
        assert_eq!(cache.get(&6), Some(6));
    }
}
