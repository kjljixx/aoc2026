fn main(){
  let l: Vec<_> = std::fs::read_to_string("inp/2.txt").unwrap().chars().collect();
  let mut p = 0;
  for i in l{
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
    let m = (n - p % 6);
    println!("m={}", m);
    p += ((m + 6) % 6) + if m != 0 {0} else {6};
    println!("{}", p);
  }
}