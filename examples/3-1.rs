use std::cmp::min;

fn main(){
  let l = std::fs::read_to_string("inp/3.txt").unwrap();
  let s = l.split('\n');
  let a = s.map(|x| {let y: Vec<_> = x.chars().collect(); return y;});
  let g: Vec<_> = a.map(|x| {x.into_iter().map(|y| {y == '#'}).collect::<Vec<_>>()}).collect();
  println!("{:?}", g);
  let mut ans = 0;
  for r in 0..g.len(){
    for c in 0..g.len(){
      for n in 1..min(g.len()-r, g.len()-c){
        println!("r{}", r);
        println!("c{}", c);
        println!("n{}", n);
        println!("g{}", g.len());
        println!("{}", min(g.len()-r, g.len()-c));
        if g[r][c] && g[r+n][c] && g[r][c+n] && g[r+n][c+n]{
          println!("r{}", r);
          println!("c{}", c);
          println!("n{}", n);
          ans += 1;
        }
      }
    }
  }
  println!("ans{}", ans);
}