use std::ops::Deref;
use std::rc::Rc;

use smart_pointers::List::{Cons, Nil};
use smart_pointers::Node;

struct MyBox<T>(T);

impl<T> MyBox<T> {
    fn new(x:T) -> MyBox<T> {
        MyBox(x)
    }
}

impl <T> Deref for MyBox<T> {

    type Target = T;

    fn deref(&self) -> &Self::Target {
        &self.0
    }    
}

struct CustomSmartPointer {
    data:String
}

impl Drop for CustomSmartPointer {
    fn drop(&mut self) {
        println!("Cleaning dataaa.....{}" , self.data);
     
    }
}

fn hello(name:&str) {
    println!("Hello {}" , name)
}
fn main() {
    let a = Rc::new(Cons(5 , Rc::new(Cons(10, Rc::new(Nil)))));
    println!("{}" , Rc::strong_count(&a));
    let b = Cons(3 , Rc::clone(&a));
    println!("{}" , Rc::strong_count(&a));
    let c = Cons(4 , Rc::clone(&a));
    // let mut head;
    // let mut node2;
    // let mut node3;

    // head = Node { data:1 , next:Box::new(node2)};
    // node2 = Node { data: 2, next: Box::new(node3)};
    // node3 = Node { data: 3, next: Box::new(Nil) }; 
    // let num = Box::new(2);

    let x = 5;
    let y = MyBox::new(x);

    let name = MyBox::new(String::from("james"));
    hello(&name);

    let c  = CustomSmartPointer {data:String::from("Hello")};
    drop(c);
    let d  = CustomSmartPointer {data:String::from("Another one")};


    assert_eq!(5 , x);
    assert_eq!(5 , *y);
    // println!("{:?}" , b)
}


