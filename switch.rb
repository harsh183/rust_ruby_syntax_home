score = 42
grade = case score
        when (50..)
          "Pass"
        when 42
          "I'll make an exception"
        else
         "Fail"
        end
puts grade
