fn main(){
  let l_w = std::fs::read_to_string("inp/4.txt").unwrap();
  let l = l_w.lines();
  let mut ans = 0;
  for b in l{
    let p: Vec<_> = b.chars().collect();
    for i in 1..=p.len(){
      let mut r = p[0..i].to_vec();
      println!("{:?}", r);
      let mut works = true;
      for j in i..p.len(){
        if r[j % i] == p[j] || r[j % i] == '?' || p[j] == '?' {
          if r[j % i] == '?'{
            r[j % i] = p[j];
          }
          continue;
        }
        else{
          works = false;
          break;
        }
      }
      if works{
        ans += i;
        println!("{i}");
        break;
      }
    }
  }
  println!("{ans}");
}