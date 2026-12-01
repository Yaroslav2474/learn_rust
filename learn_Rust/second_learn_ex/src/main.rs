fn find_even(numbers: &[i32])->Option<i32> {

    for &num in numbers {
        if num % 2 == 0{
            return Some(num);
        }
    }
    None
}


fn main() {

    let list_with_even = vec![1,3,5,8,10];
    let list_only_odd = vec![1,3,5,7];

    if let Some(even) = find_even(&list_with_even) {
        println!("Четное число: {}", even);
    } else {
        println!("Четных чисел нет!");
    }

    if let Some(even) = find_even(&list_only_odd) {
        println!("Четное число: {}", even);
    } else {
        println!("Четных чисел нет!");
    }

}
