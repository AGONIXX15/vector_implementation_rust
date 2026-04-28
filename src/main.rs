use std::alloc::{self, Layout, alloc, dealloc};
use std::fmt;
use std::marker::PhantomData;
use std::ops::{Index, IndexMut};
use std::ptr;

struct Vec<T> {
    data: *mut T,
    len: usize,
    cap: usize,
}

impl<T> Vec<T> {
    fn new() -> Self {
        Self {
            data: ptr::null_mut(),
            len: 0,
            cap: 0,
        }
    }

    fn iter(&self) -> Iter<'_, T> {
        Iter {
            ptr: self.data,
            end: unsafe { self.data.add(self.len)},
            _marker: std::marker::PhantomData
        }
    }

    fn with_capacity(cap: usize) -> Self {
        if cap == 0 {
            return Self::new();
        }
        let layout = Layout::array::<T>(cap).unwrap();

        let ptr = unsafe { alloc(layout) as *mut T };

        if ptr.is_null() {
            panic!("alloc failed");
        }

        Self {
            data: ptr,
            len: 0,
            cap,
        }
    }

    fn push(&mut self, value: T) {
        if self.cap == self.len {
            self.grow();
        }
        unsafe {
            self.data.add(self.len).write(value);
        }
        self.len += 1;
    }

    fn grow(&mut self) {
        let new_cap = if self.cap == 0 { 1 } else { self.cap * 2 };

        let new_layout = Layout::array::<T>(new_cap).unwrap();
        let new_ptr = unsafe { alloc(new_layout) as *mut T };

        if new_ptr.is_null() {
            panic!("error allocating");
        }

        unsafe {
            ptr::copy_nonoverlapping(self.data, new_ptr, self.len);
        }
        if self.cap != 0 {
            let old_layout = Layout::array::<T>(self.cap).unwrap();

            unsafe {
                dealloc(self.data as *mut u8, old_layout);
            }
        }

        self.data = new_ptr;
        self.cap = new_cap;
    }

    fn pop(&mut self) -> Option<T> {
        if self.len == 0 {
            return None;
        }

        self.len -= 1;

        unsafe { Some(self.data.add(self.len).read()) }
    }

    fn get(&self, index: usize) -> Option<&T> {
        if index >= self.len {
            return None;
        }

        unsafe { Some(&*self.data.add(index)) }
    }

    fn get_mut(&mut self, index: usize) -> Option<&mut T> {
        if index >= self.len {
            return None;
        }

        unsafe { Some(&mut *self.data.add(index)) }
    }

    fn insert(&mut self, index: usize, value: T) {
        if index > self.len {
            return;
        }

        if self.len == self.cap {
            self.grow();
        }

        unsafe {
            ptr::copy(
                self.data.add(index),
                self.data.add(index + 1),
                self.len - index,
            );
            self.data.add(index).write(value);
        }
    }

    fn remove(&mut self, index: usize) -> T {
        assert!(index < self.len);
        unsafe {
            let value = self.data.add(index).read();
            ptr::copy(
                self.data.add(index + 1),
                self.data.add(index),
                self.len - index - 1,
            );
            self.len -= 1;
            value
        }
    }
}

impl<T> IndexMut<usize> for Vec<T> {
    fn index_mut(&mut self, index: usize) -> &mut T {
        self.get_mut(index).expect("index out of bounds")
    }
}

impl<T> Index<usize> for Vec<T> {
    fn index(&self, index: usize) -> &T {
        self.get(index).expect("index out of bounds")
    }

    type Output = T;
}

impl<T> Drop for Vec<T> {
    fn drop(&mut self) {
        if self.cap == 0 {
            return;
        }

        unsafe {
            for i in 0..self.len {
                ptr::drop_in_place(self.data.add(i));
            }
        }

        let layout = Layout::array::<T>(self.cap).unwrap();
        unsafe {
            dealloc(self.data as *mut u8, layout);
        }
    }
}

impl<T: fmt::Debug> fmt::Debug for Vec<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut list = f.debug_list();

        for i in 0..self.len {
            unsafe {
                list.entry(&*self.data.add(i));
            }
        }

        list.finish()
    }
}

impl<T: fmt::Display> fmt::Display for Vec<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[")?;
        for i in 0..self.len {
            unsafe {
                write!(f, "{}", &*self.data.add(i))?;
            }
            if i != self.len - 1 {
                write!(f, ", ")?;
            }
        }
        write!(f, "]")
    }
}

struct Iter<'a, T> {
    ptr: *const T,
    end: *const T,
    _marker: PhantomData<&'a T>,
}

impl<'a, T> Iterator for Iter<'a, T> {
    type Item = &'a T;

    fn next(&mut self) -> Option<Self::Item> {
        if self.ptr == self.end {
            return None;
        }

        unsafe {
            let item = &*self.ptr;
            self.ptr = self.ptr.add(1);
            Some(item)
        }
    }
}

fn main() {
    let mut v = Vec::<i32>::new();
    for i in 1..10 {
        v.push(i);
    }
    for x in v.iter() {
        print!("{} ", x)
    }
    println!("");
    println!("{}", v);
}
