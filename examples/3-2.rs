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
      for dr in 0..g.len()-r{
        for dc in 1..g.len()-c{
          if dr == dc && dr == 0{
            continue;
          }
          // (r, c), (r+dr, c+dc), (r+dr+dc, c+dc-dr), (r+dc, c-dr)
          if r+dr+dc >= g.len() || c+dc < dr || r+dc >= g.len() || c < dr{
            continue;
          }
          if g[r][c] && g[r+dr][c+dc] && g[r+dr+dc][c+dc-dr] && g[r+dc][c-dr]{
            ans += 1;
            println!("r{}", r);
            println!("c{}", c);
            println!("dr{}", dr);
            println!("dc{}", dc);
          }
        }
      }
    }
  }
  println!("ans{}", ans);
}