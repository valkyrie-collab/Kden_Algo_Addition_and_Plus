fn main() {
    let arr: [i32; 6] = [-2, 3, 1, 2, 1, 5];
    let mut cur_sum: i32 = 0;
    let mut max: i32 = i32::MIN;

    for xr in arr {
        cur_sum = (cur_sum + xr).max(xr);
        max = max.max(cur_sum);
    }

    println!("Max sum: {}", max);

    let mut min_cur_sum: i32 = 1;
    let mut max_cur_sum: i32 = 1;
    let mut max: i32 = i32::MIN;
    let mut min: i32 = i32::MAX;

    for xr in arr {
        min_cur_sum *= xr;
        max_cur_sum *= xr;

        if min_cur_sum > max_cur_sum {
            max_cur_sum = min_cur_sum;
        }         

        min_cur_sum = min_cur_sum.min(xr);
        max_cur_sum = max_cur_sum.max(xr);
        min = min.min(min_cur_sum);
        max = max.max(max_cur_sum);
    }

    println!("Multiply max: {}", max);
}
