# Day 01 

Puzzle: https://adventofcode.com/2026/day/1

# Part 1
Approach: 
- Save unique numbers to a hashset, increment on duplicate Multipy at the end.

Findings: 
- HashSet needed to be hashmap, set doesn't store value, I knew that...
- This is likely not optimal, passing Vec to hashmap to Vec. Memory can also likely be improved here.

# Part 2
What Changed:
- Simply a change of the Slice to the last 3 instead of first 3.

# What Went Wrong
- Aforementioned hashset being the wrong collection
- fs::read needed to be fs::read_to_string, then parsed. Likely a better way to do this as well.

# Runtime
## Part 1: Average Time 4.948148ms
## Part 2: Average Time 4.644997ms
