//
// x(42) -> x(43)
// y(&x)          -> *y(43)
fn main() {
    let mut x;

    x = 42;
    assert_eq!(x, 42);
    let _y = &x;
    x = 43;
    println!("x={x}");
    //assert_eq!(*y, 43);
    let mut r = Box::new(42);
    println!("before *r={}", *r);
    replace_with_84(&mut r);
    println!("after *r={}", *r);
}

fn replace_with_84(s: &mut Box<i32>) {
    // cannot move out of a mutable reference
    // let was = *s;
    let was = std::mem::take(s);
    println!("was={was}");
    *s = was;
    println!("*s={}", *s);
    let mut r = Box::new(84);
    std::mem::swap(s, &mut r);
    println!("r={r}");
}
