use std::collections::HashMap;

#[derive(Debug, Clone)]
pub enum Value {
    String(String),
    Array(Vec<Value>),
}

#[derive(Default)]
pub struct Data {
    len: u64,
    dict: HashMap<String, Value>,
}

impl Data {
    pub fn del(&mut self, key: &str) -> Result<(), String> {
        if !self.dict.contains_key(key) {
            return Err("Записи с таким ключем нет".to_owned());
        }
        self.len -= 1;
        self.dict.remove(key);
        Ok(())
    }

    pub fn exists(&self, key: &str) -> bool {
        if !self.dict.contains_key(key) {
            return false;
        }
        true
    }

    pub fn set(&mut self, key: &str, value: Value) -> Result<(), String> {
        if self.dict.contains_key(key) {
            return Err("Записm с таким ключем уже есть".to_owned());
        }
        self.dict.insert(key.to_owned(), value);
        self.len += 1;
        Ok(())
    }

    pub fn get(&self, key: &str) -> Result<Value, String> {
        if !self.dict.contains_key(key) {
            return Err("Записи с таким ключем нет".to_owned());
        }
        match self.dict.get(key) {
            Some(val) => return Ok(val.clone()),
            None => return Err("Ошибка получения значения".to_owned()),
        }
    }
}
