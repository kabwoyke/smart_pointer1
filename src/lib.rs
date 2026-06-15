use std::rc::Rc;

#[derive(Debug)]
pub enum List {
    Cons(i32 , Rc<List>),
    Nil
}

pub struct Node {
    pub data:i32,
    pub next:Box<Node>
}