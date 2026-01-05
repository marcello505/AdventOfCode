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
		let rotation = rotation_buffer.parse::<i32>()
		    .expect("Couldn't parse rotationBuffer into i32");
		// 2. rotate dial with modulo 100
		//    If a rotation is 100 the position doesn't change.
		dial += rotation % 100;
		// 3. handle overflow
		if dial < 0
		{
		    dial = 100 + dial;
		}
		else if dial > 99
		{
		    dial = dial - 100;
		}
		// 4. if zero, increase zeroCount
		if dial == 0
		{
		    zero_count += 1;
		}
		// 5. clear rotationBuffer
		rotation_buffer.clear();

		println!("The zero_count is {}, the current dial is set to {}", zero_count, dial);
	    },
	    'R' => (),
	    _ => rotation_buffer.push(c)
	}
    }
    
    println!("The zero_count is {}, the current dial is set to {}", zero_count, dial);
}
