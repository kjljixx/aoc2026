fn main(){
  let l: Vec<_> = std::fs::read_to_string("inp/2.txt").unwrap().chars().collect();
  let mut p = 0;
  let mut c = [0, 0, 0, 0, 0, 0];
  for i in l.iter(){
    println!("{}", i);
    let n = match i {
      'r' => 0,
      'o' => 1,
      'y' => 2,
      'g' => 3,
      'b' => 4,
      'v' => 5,
      _ => 0
    };
    c[n] += 1;
  }
  for i in 0..l.len(){
    let m = p % 6;
    for t in 0..6{
      println!{"m{}", m};
      println!("t{}", t);
      let g: usize = ((m-(t as i32)+6) % 6) as usize;
      if c[g] > 0{
        p += 6-t;
        println!("c[g]{}", c[g]);
        c[g] -= 1;
        println!("t={}", t);
        println!("{}", p);
        break
      }
    }
  }
}