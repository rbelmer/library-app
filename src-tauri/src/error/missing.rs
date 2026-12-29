use core::fmt;
use std::fmt::{Debug, Display};


#[derive(Debug,Clone,Copy)]
pub struct MissingError<T: Debug + Display> {
    v: T
}

impl<T: Debug + Display> MissingError<T> {
    pub fn new(v: T) -> Self {
        Self { v }
    }
}

impl<T: Debug + Display> fmt::Display for MissingError<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f,"no result found for the value {}",self.v)
    }
}

impl<T: Debug + Display> std::error::Error for MissingError<T> {}