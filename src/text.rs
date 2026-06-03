fn upper_script(line: i32) -> String
{
    line.to_string().chars().map(|c| match c {
        '0' => '\u{2070}',
        '1' => '\u{00B9}',
        '2' => '\u{00B2}',
        '3' => '\u{00B3}',
        '4' => '\u{2074}',
        '5' => '\u{2075}',
        '6' => '\u{2076}',
        '7' => '\u{2077}',
        '8' => '\u{2078}',
        '9' => '\u{2079}',
        _ => c,
    }).collect()
}

pub fn write_line(arr: (i32, Vec<i32>)) -> String
{
    let mut ans: String = "".to_string();

    ans.push_str(&arr.0.to_string());
    // ans.push_str("*");

    for i in 0..arr.1.len()
    {
        if i % 2 == 0
        {
            ans.push_str("a\u{207A}");
            ans.push_str(&upper_script(arr.1[i]));
        }
        else {
            ans.push_str("a");
            ans.push_str(&upper_script(arr.1[i]));
        }
    }

    ans
}