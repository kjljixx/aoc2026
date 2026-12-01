l = []

with open("inp/1-1.txt", "r") as f:
  l = list(map(int, f.readlines()))

print(l)

cnt = {}
for a in l:
  cnt[a] = cnt.get(a, 0) + 1

print(cnt)
cnt = sorted(cnt.items(), key=lambda x: x[1])

#p1
print(cnt[-3][0]*cnt[-2][0]*cnt[-1][0])

#p2
print(cnt[0][0]*cnt[1][0]*cnt[2][0])