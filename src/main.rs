fn main() {
    let arr = [
        "first", "second", "third", "fourth", "fifth", "sixth", "seventh", "eighth", "ninth",
        "tenth", "eleventh", "twelfth",
    ];
    let lyrics = [
        "Twelve drummers drumming",
        "Eleven pipers piping",
        "Ten lords a-leaping",
        "Nine ladies dancing",
        "Eight maids a-milking",
        "Seven swans a-swimming",
        "Six geese a-laying",
        "Five golden rings",
        "Four calling birds",
        "Three french hens",
        "Two turtle doves and",
        "A partridge in a pear tree",
    ];

    println!("{}", "=".repeat(60));
    for i in 0..11 {
        println!(
            "On the {} day of Christmas, my true love sent to me",
            arr[i]
        );
        for j in (0..=i).rev() {
            println!("{}", lyrics[12 - j - 1]);
        }

        println!("{}", "=".repeat(60));
    }
}
