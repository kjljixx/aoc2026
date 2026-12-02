use std::collections::HashMap;

fn main() {
    let l = std::fs::read("inp/1-1.txt");
    let s = String::from_utf8(l.unwrap()).unwrap();
    println!("{}", s);
    let n: Vec<i32> = s.lines().map(|x| x.parse().unwrap()).collect();
    println!("{:?}", n);
    let mut c: HashMap<i32, i32> = HashMap::new();
    n.into_iter().for_each(|x| {let y = c.entry(x).or_insert(0); *y += 1;});
    println!("{:?}", c);
    let mut cv: Vec<_> = c.into_iter().collect();
    cv.sort_by(|x, y| {x.1.cmp(&y.1)});
    println!("{:?}", cv);
    let f = cv.last_chunk::<3>().unwrap();
    let ans: i32 = f.iter().map(|x| x.0).product();
    println!("{}", ans)
}