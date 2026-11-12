nums = [1, 2, 3];
odd_sq_product = nums.select {|item| item % 2 == 1}
  .map {|item| item * item}
  .reduce {|acc, item| acc * item}
puts odd_sq_product.inspect
