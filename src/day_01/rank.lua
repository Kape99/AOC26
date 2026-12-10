-- Day 01: count how often each number repeats, ranked by count (highest first).
-- Counterpart of the Rust implementation in mod.rs.
--
-- Run:   lua src/day_01/rank.lua [path/to/input.txt]
-- (defaults to src/day_01/test_input.txt)

local M = {}

-- Parse lines: keep only lines that are valid numbers (like filter_map + parse).
function M.parse_nums(text)
  local nums = {}
  for line in text:gmatch("[^\r\n]+") do
    local n = tonumber(line:match("^%s*(.-)%s*$"))
    if n then
      nums[#nums + 1] = n
    end
  end
  return nums
end

-- Count occurrences, then sort by count descending.
-- Returns a list of {number, count} pairs.
function M.rank_by_count(text)
  local counts = {} -- number -> count (a Lua table used as a hash map)
  for _, n in ipairs(M.parse_nums(text)) do
    counts[n] = (counts[n] or 0) + 1
  end

  local ranked = {}
  for number, count in pairs(counts) do
    ranked[#ranked + 1] = { number, count }
  end

  table.sort(ranked, function(a, b) return a[2] > b[2] end)
  return ranked
end

-- Same placeholder tests as the Rust version.
function M.run_tests()
  local ranked = M.rank_by_count("5\n3\n5\n5\n3")
  assert(ranked[1][1] == 5 and ranked[1][2] == 3, "expected (5,3) first")
  assert(ranked[2][1] == 3 and ranked[2][2] == 2, "expected (3,2) second")
  assert(#ranked == 2, "expected exactly 2 entries")

  assert(#M.rank_by_count("") == 0, "empty input should yield nothing")

  print("tests ok")
end

local function main(path)
  local f = assert(io.open(path, "r"), "cannot open " .. path)
  local text = f:read("*a")
  f:close()

  for _, pair in ipairs(M.rank_by_count(text)) do
    print(pair[1] .. ": " .. pair[2])
  end
end

if arg then
  M.run_tests()
  main(arg[1] or "src/day_01/test_input.txt")
end

return M
