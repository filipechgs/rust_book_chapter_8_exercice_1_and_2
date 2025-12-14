/* 
    https://doc.rust-lang.org/book/ch08-03-hash-maps.html

    1. Given a list of integers, use a vector and return the median (when sorted, the value in the middle position) and mode (the value that occurs most often; a hash map will be helpful here) of the list.
    
    2. Convert strings to pig latin. The first consonant of each word is moved to the end of the word and ay is added, so first becomes irst-fay. Words that start with a vowel have hay added to the end instead (apple becomes apple-hay). Keep in mind the details about UTF-8 encoding!
*/
fn main() {
    println!("\nEXECICE 1\n");
    solve_exercice_1();

    println!("\nEXECICE 2\n");
    solve_exercice_2(String::from("Rust is a modern systems programming language, originally developed by Mozilla, that combines low-level performance — comparable to C++ — with strong memory safety guarantees, preventing common bugs like null pointer dereferencing, data races, and buffer overflows, all without a garbage collector. Its unique ownership and borrowing system enforces these rules at compile time, enabling safe concurrency and efficient memory management. This makes Rust an increasingly popular choice for performance-critical, reliable software, including operating systems, web browsers, game engines, networking tools, and backend infrastructure."));
    

}

fn solve_exercice_1 () {
    use rand;
    use std::collections::HashMap;

    let mut integers: Vec<usize> = Vec::new();
    let mut rng: usize;
    let mut counter: usize = 0;
    
    while counter <= 100 {
        rng = rand::random_range(0..50);
        integers.push(rng);
        
        counter += 1;    
    }

    integers.sort();

    // FIND MEDIAN:
    let median: usize = {
        integers[integers.len() / 2]
    };

    println!("MEDIAN:\n   The median is '{}'.\n", median);

    // FIND MODE:
    let mut mode_hash: HashMap<usize, usize> = HashMap::new();
    
    for i in integers {
        mode_hash.entry(i).and_modify(|e| { *e += 1 }).or_insert(1);
    }

    // println!("{mode_hash:#?}");

    let mut mode: (usize, usize) = (0, 0);

    for (k, v) in mode_hash {
        if k != mode.0 && v > mode.1 {
            mode.0 = k;
            mode.1 = v;
        }
    }

    println!("MODE:\n   The integer '{}' is the mode and it apears '{}' times.", mode.0, mode.1);
}

fn solve_exercice_2 (text: String) {
    let vowels = ['a', 'e', 'i', 'o', 'u'];   
    let words: Vec<&str> = text.split(' ').collect();
    let mut pig_latin_text: String = String::new();

    for word in words {
        let mut pl_word = String::from(word);

        if word.starts_with(vowels) {
            pl_word.push_str("-hay ");
            pig_latin_text.push_str(&pl_word);
        }

        else {
            let first_vowel = pl_word.remove(0);
            pl_word.push_str(&first_vowel.to_string());
            pl_word.push_str("-ay ");    
            pig_latin_text.push_str(&pl_word);
        }
    }
    println!("{}", pig_latin_text);
}