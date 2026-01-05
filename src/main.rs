use std::fs;

fn main() {
    let mut zero_count: i32 = 0;
    let mut dial: i32 = 50;
    let input = fs::read_to_string("day1_input.txt")
        .expect("Couldn't find input string!");

    let mut rotation_buffer = String::new();

    for c in input.chars()
    {
	match c
	{
	    'L' => rotation_buffer.push('-'),
	    '\n' => {
		// 1. convert buffer to number
		let mut rotation = rotation_buffer.parse::<i32>()
		    .expect("Couldn't parse rotationBuffer into i32");

		// 2. loop as long as rotation is not 0
		while rotation != 0
		{
		    // 3. rotate by 1 number and reduce rotation count
		    if rotation < 0
		    {
			dial -= 1;
			rotation += 1;
		    }
		    else
		    {
			dial += 1;
			rotation -= 1;
		    }

		    // 4. handle overflow
		    if dial < 0
		    {
			dial = 99;
		    }
		    else if dial > 99
		    {
			dial = 0;
		    }

		    // 5. check for zero
		    if dial == 0
		    {
			zero_count += 1;
		    }
		}

		// 6. clear rotationBuffer
		rotation_buffer.clear();
	    },
	    'R' => (),
	    _ => rotation_buffer.push(c)
	}
    }
    
    println!("The zero_count is {}, the current dial is set to {}", zero_count, dial);
}
