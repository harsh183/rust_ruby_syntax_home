exclusive_range = 1...3
inclusive_range=1..3
puts "1 + 2 = #{exclusive_range.sum}"
puts "1 + 2 + 3 = #{inclusive_range.sum}"

unbounded_range_end = 100..;
unbounded_range_start = ..99
puts "#{unbounded_range_end} #{unbounded_range_start}"
