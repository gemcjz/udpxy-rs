use std::collections::{VecDeque, HashMap};
use std::fmt::Debug;
use std::task::Poll;

use tokio::sync::Mutex;

#[derive(Debug)]
struct RawData<U> {
    data_list: VecDeque<U>,
}

impl<U> RawData<U> {
    fn new() -> Self {
        let data_list = VecDeque::with_capacity(1500);
        RawData{ data_list }
    }

    //向缓存添加数据
    fn push(&mut self, data: U) {
        //限制缓存最大数据量为1500条，超过则删除最早的一条
        if self.data_list.len() >= 1500 {
            self.data_list.pop_front();
        }
        self.data_list.push_back(data);
    }

    //从缓存获取一条数据，获取后从缓存删除该数据
    fn pop(&mut self) -> Option<U> {
        self.data_list.pop_front()
    }

    fn size(&self) -> usize {
        self.data_list.len()
    }
}

#[derive(Debug)]
pub struct Cache<T, U> {
    data_map: Mutex<HashMap<T, RawData<U>>>,
    key: Mutex<Option<T>>,
}

impl<T: Eq + std::hash::Hash + Copy, U> Cache<T, U>
{
    pub fn new() -> Self {
        let data_map = HashMap::with_capacity(16);
        Cache { data_map: Mutex::new(data_map), key: Mutex::new(None) }
    }

    //向缓存添加数据
    pub fn push(&self, key: T, data: U) {
        let mut data_map = self.data_map.try_lock().unwrap();
        match data_map.get_mut(&key) {
            Some(raw_data) => {
                raw_data.push(data);
            },
            None => {
                let mut raw_data = RawData::new();
                raw_data.push(data);
                data_map.insert(key, raw_data);
            }
        }
    }

    //异步从缓存获取一条数据，获取后从缓存删除该数据
    pub async fn pop(&self, key: T) -> U {
        let mut key_lock  = self.key.try_lock().unwrap();
        *key_lock = Some(key);
        drop(key_lock);
        self.await
    }

    //删除某个key对应的缓存数据
    pub fn remove(&self, key: T) {
        let mut data_map = self.data_map.try_lock().unwrap();
        data_map.remove(&key);
    }

    //获取某个key对应的缓存数据量
    pub fn size(&self, key: T) -> usize {
        let data_map = self.data_map.try_lock().unwrap();
        match data_map.get(&key) {
            Some(raw_data) => {
                raw_data.size()
            },
            None => {
                0
            }
        }
    }

    //判断某个key是否存在
    pub fn is_exist_key(&self, key: &T) -> bool {
        let data_map = self.data_map.try_lock().unwrap();
        data_map.contains_key(key)
    }
}

impl<T: Debug, U: Debug> ToString for Cache<T, U> {
    fn to_string(&self) -> String {
        let data_map = self.data_map.try_lock().unwrap();
        let mut string = String::with_capacity(256);
        for (key, raw_data) in data_map.iter() {
            for data in raw_data.data_list.iter() {
                string.push_str(&format!("{:?}:{:?}\n", key, data));
            }
        }
        string
    }
}


impl<T: Eq + std::hash::Hash + Copy, U> Future for &Cache<T, U> {
    type Output = U;
    
    fn poll(self: std::pin::Pin<&mut Self>, cx: &mut std::task::Context<'_>) -> Poll<Self::Output> {
        let key_lock  = self.key.try_lock().unwrap();
        let key = *key_lock;
        drop(key_lock);
        match key {
            Some(key) => {
                let mut data_map = self.data_map.try_lock().unwrap();
                match data_map.get_mut(&key) {
                    Some(raw_data) => {
                        match raw_data.pop() {
                            Some(data) => {
                                Poll::Ready(data)
                            },
                            None => {
                                let walker = cx.waker().clone();
                                tokio::spawn(async move {
                                    tokio::time::sleep(std::time::Duration::from_micros(100)).await;
                                    walker.wake();
                                });
                                Poll::Pending
                            }
                        }
                    },
                    None => {
                        drop(data_map);
                        let walker = cx.waker().clone();
                        tokio::spawn(async move {
                            tokio::time::sleep(std::time::Duration::from_micros(100)).await;
                            walker.wake();
                        });
                        Poll::Pending
                    }
                }
            }
            None => {
                panic!("key is None");
            }
        }
    }
}

// impl<T, U> Iterator for Cache<T, U> {
//     type Item = (T, U);

//     fn next(&mut self) -> Option<Self::Item> {
//         todo!()
//     }
// }