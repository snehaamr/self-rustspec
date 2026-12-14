// borrows `name`. caller still has the original.
pub fn greet(name: &str) -> String {
    format!("Hello, {name}!")
}

// same String, grown in place. needs mut.
pub fn excited(name: &str) -> String {
    let mut greeting = String::from("Hello, ");
    greeting.push_str(name);
    greeting.push('!');
    greeting
}

// second `let name` shadows the first: &str, then String. no mut.
pub fn quiet_greet(raw: &str) -> String {
    let name = raw.trim();
    let name = name.to_lowercase();
    format!("Hello, {name}!")
}

// takes the String. using `name` after this call won't compile.
pub fn into_shout(name: String) -> String {
    format!("{}!", name.to_uppercase())
}

// i32 is Copy, so both bindings still work. String is not.
pub fn copied_count(count: i32) -> (i32, i32) {
    let saved = count;
    (count, saved)
}

// change the caller's String. we don't take ownership.
pub fn push_bang(greeting: &mut String) {
    greeting.push('!');
}

// len() is done before push. if `seen` were still borrowed here, this
// wouldn't compile:
//   let seen = greeting.as_str();
//   greeting.push('!');
//   let _ = seen;
pub fn len_then_bang(greeting: &mut String) -> usize {
    let len = greeting.len();
    greeting.push('!');
    len
}

// points into `text`. don't return a borrow of a local String.
pub fn first_word(text: &str) -> &str {
    text.split_whitespace().next().unwrap_or("")
}

// None instead of "" when there's no word.
pub fn maybe_first_word(text: &str) -> Option<&str> {
    text.split_whitespace().next()
}

// match has to cover Some and None.
pub fn greet_first_word(text: &str) -> String {
    match maybe_first_word(text) {
        Some(word) => format!("Hello, {word}!"),
        None => String::from("Hello!"),
    }
}

// if let only names the Some case. no word -> give the text back.
pub fn greet_if_some(text: &str) -> String {
    if let Some(word) = maybe_first_word(text) {
        format!("Hello, {word}!")
    } else {
        text.to_string()
    }
}

// Hello carries a name. Wave doesn't. not Copy, because of the String.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Greeting {
    Hello(String),
    Wave,
}

// match on a borrow, so Hello(name) is &String, not a move.
pub fn describe(greeting: &Greeting) -> String {
    match greeting {
        Greeting::Hello(name) => format!("Hello, {name}!"),
        Greeting::Wave => String::from("wave"),
    }
}

// all fields at once. Greeting is one variant at a time.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Person {
    pub name: String,
}

impl Person {
    // Person::new, not a method. no self.
    pub fn new(name: &str) -> Self {
        Self {
            name: name.to_string(),
        }
    }

    // blank name is an error. new() would still build a Person.
    pub fn try_new(name: &str) -> Result<Self, &'static str> {
        let name = name.trim();
        if name.is_empty() {
            Err("name is empty")
        } else {
            Ok(Self::new(name))
        }
    }

    pub fn greeting(&self) -> String {
        format!("Hello, {}!", self.name)
    }

    // &mut self. greeting() can't call this.
    pub fn rename(&mut self, name: &str) {
        self.name = name.to_string();
    }

    // consumes self. person is gone after this.
    pub fn into_name(self) -> String {
        self.name
    }
}

// both Ok and Err. drop the Err arm and it won't compile.
pub fn greet_checked(name: &str) -> String {
    match Person::try_new(name) {
        Ok(person) => person.greeting(),
        Err(message) => format!("cannot greet: {message}"),
    }
}

// ? returns the Err early. error type has to be &str, same as try_new.
pub fn try_greet(name: &str) -> Result<String, &'static str> {
    let person = Person::try_new(name)?;
    Ok(person.greeting())
}

// try_new's error is &str. we want usize, so map_err first, then ?.
pub fn try_greet_len(name: &str) -> Result<String, usize> {
    let person = Person::try_new(name).map_err(|message| message.len())?;
    Ok(person.greeting())
}

// map touches Ok only. Err skips the closure.
pub fn try_greet_upper(name: &str) -> Result<String, &'static str> {
    Person::try_new(name).map(|person| person.greeting().to_uppercase())
}

// and_then so we don't end up with Result<Result<...>>.
pub fn try_greet_short(name: &str, limit: usize) -> Result<String, &'static str> {
    Person::try_new(name).and_then(|person| {
        if person.name.len() > limit {
            Err("name is too long")
        } else {
            Ok(person.greeting())
        }
    })
}

// or_else only runs when the first name is blank.
pub fn try_greet_or(name: &str, fallback: &str) -> Result<String, &'static str> {
    Person::try_new(name)
        .or_else(|_| Person::try_new(fallback))
        .map(|person| person.greeting())
}

// fallback is built either way, and the error message is dropped.
pub fn greet_or_wave(name: &str) -> String {
    try_greet(name).unwrap_or(String::from("Hello!"))
}

// closure runs only on Err, and it can see the message.
pub fn greet_or_explain(name: &str) -> String {
    try_greet(name).unwrap_or_else(|message| format!("cannot greet: {message}"))
}

pub fn push_greeting(name: &str) -> Vec<String> {
    let mut greetings = Vec::new();
    greetings.push(greet(name));
    greetings
}

pub fn greet_both(first: &str, second: &str) -> Vec<String> {
    let names = [first, second];
    let mut greetings = Vec::new();
    for name in names {
        greetings.push(greet(name));
    }
    greetings
}

// slice, so the length isn't stuck at 2.
pub fn greet_all(names: &[&str]) -> Vec<String> {
    let mut greetings = Vec::new();
    for name in names {
        greetings.push(greet(name));
    }
    greetings
}

// get -> None past the end. names[index] would panic.
pub fn greet_at(names: &[&str], index: usize) -> Option<String> {
    match names.get(index) {
        Some(name) => Some(greet(name)),
        None => None,
    }
}

// panics if index is past the end.
pub fn greet_nth(names: &[&str], index: usize) -> String {
    greet(names[index])
}

// start included, end not. 1..3 is indexes 1 and 2.
pub fn greet_range(names: &[&str], start: usize, end: usize) -> Vec<String> {
    greet_all(&names[start..end])
}

// map doesn't run until collect builds the Vec.
pub fn greet_each(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| greet(name)).collect()
}

// filter drops blanks. it runs when collect does, same as map.
pub fn greet_filled(names: &[&str]) -> Vec<String> {
    names
        .iter()
        .filter(|name| !name.trim().is_empty())
        .map(|name| greet(name.trim()))
        .collect()
}

// None drops the name. Some keeps the greeting. one step, not filter then map.
pub fn greet_kept(names: &[&str]) -> Vec<String> {
    names
        .iter()
        .filter_map(|name| {
            let name = name.trim();
            if name.is_empty() {
                None
            } else {
                Some(greet(name))
            }
        })
        .collect()
}

// (index, name). indexes start at 0.
pub fn greet_numbered(names: &[&str]) -> Vec<(usize, String)> {
    names
        .iter()
        .enumerate()
        .map(|(index, name)| (index, greet(name)))
        .collect()
}

// first match, or None. stops there. enumerate walks every name.
pub fn find_name(names: &[&str], wanted: &str) -> Option<usize> {
    names.iter().position(|name| *name == wanted)
}

// true when every name fits. an empty slice is true: nothing failed.
pub fn all_short(names: &[&str], limit: usize) -> bool {
    names.iter().all(|name| name.len() <= limit)
}

// true when one name is too long. an empty slice is false: nothing matched.
pub fn any_long(names: &[&str], limit: usize) -> bool {
    names.iter().any(|name| name.len() > limit)
}

// first name past the limit, greeted. None if every name fits. any only says yes or no.
pub fn greet_long(names: &[&str], limit: usize) -> Option<String> {
    match names.iter().find(|name| name.len() > limit) {
        Some(name) => Some(greet(name)),
        None => None,
    }
}

// running total of the lengths. starts at 0. an empty slice stays 0.
pub fn total_len(names: &[&str]) -> usize {
    names.iter().fold(0, |sum, name| sum + name.len())
}

// first n greetings. a shorter slice just ends. indexing past the end would panic.
pub fn greet_first(names: &[&str], n: usize) -> Vec<String> {
    names.iter().take(n).map(|name| greet(name)).collect()
}

// drop the first n, greet the rest. skipping past the end is an empty list.
pub fn greet_rest(names: &[&str], n: usize) -> Vec<String> {
    names.iter().skip(n).map(|name| greet(name)).collect()
}

// last name first. take and skip still go front to back.
pub fn greet_backwards(names: &[&str]) -> Vec<String> {
    names.iter().rev().map(|name| greet(name)).collect()
}

// pair each title with a name. stops when the shorter list ends.
pub fn greet_with(titles: &[&str], names: &[&str]) -> Vec<String> {
    titles
        .iter()
        .zip(names)
        .map(|(title, name)| format!("Hello, {title} {name}!"))
        .collect()
}

// greet the first list, then the second. zip would pair them instead.
pub fn greet_then(first: &[&str], second: &[&str]) -> Vec<String> {
    first.iter().chain(second).map(|name| greet(name)).collect()
}

// each line can hold several words. they land in one list. map would nest the splits.
pub fn greet_words(lines: &[&str]) -> Vec<String> {
    lines
        .iter()
        .flat_map(|line| line.split_whitespace())
        .map(greet)
        .collect()
}

// short names first, long names second. order inside each list stays.
pub fn split_by_len(names: &[&str], limit: usize) -> (Vec<String>, Vec<String>) {
    names
        .iter()
        .map(|name| name.to_string())
        .partition(|name| name.len() <= limit)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn greet_keeps_the_name() {
        let name = String::from("Ada");
        let greeting = greet(&name);
        assert_eq!(greeting, "Hello, Ada!");
        assert_eq!(name, "Ada");
    }

    #[test]
    fn excited_same_as_greet() {
        assert_eq!(excited("Ada"), greet("Ada"));
    }

    #[test]
    fn quiet() {
        assert_eq!(quiet_greet("  Ada  "), "Hello, ada!");
    }

    #[test]
    fn shout() {
        let name = String::from("ada");
        let shouted = into_shout(name);
        assert_eq!(shouted, "ADA!");
    }

    #[test]
    fn copy_count() {
        let count = 3;
        let (left, right) = copied_count(count);
        assert_eq!((left, right), (3, 3));
        assert_eq!(count, 3);
    }

    #[test]
    fn bang() {
        let mut greeting = String::from("Hello, Ada");
        push_bang(&mut greeting);
        assert_eq!(greeting, "Hello, Ada!");
    }

    #[test]
    fn len_then_bang_on_hello() {
        let mut greeting = String::from("Hello");
        let len = len_then_bang(&mut greeting);
        assert_eq!(len, 5);
        assert_eq!(greeting, "Hello!");
    }

    #[test]
    fn first_word_of_hello_ada() {
        let text = String::from("Hello Ada");
        let word = first_word(&text);
        assert_eq!(word, "Hello");
        assert_eq!(text, "Hello Ada");
        assert_eq!(first_word("   "), "");
    }

    #[test]
    fn maybe_first_word_some_and_none() {
        assert_eq!(maybe_first_word("Hello Ada"), Some("Hello"));
        assert_eq!(maybe_first_word("   "), None);
        assert_eq!(maybe_first_word(""), None);
    }

    #[test]
    fn greet_first_word_both() {
        assert_eq!(greet_first_word("Ada Lovelace"), "Hello, Ada!");
        assert_eq!(greet_first_word("   "), "Hello!");
    }

    #[test]
    fn greet_if_some_both() {
        assert_eq!(greet_if_some("Ada Lovelace"), "Hello, Ada!");
        assert_eq!(greet_if_some("   "), "   ");
    }

    #[test]
    fn describe_hello_and_wave() {
        let greeting = Greeting::Hello(String::from("Ada"));
        assert_eq!(describe(&greeting), "Hello, Ada!");
        assert_eq!(greeting, Greeting::Hello(String::from("Ada")));
        assert_eq!(describe(&Greeting::Wave), "wave");
    }

    #[test]
    fn person_greeting() {
        let ada = Person {
            name: String::from("Ada"),
        };
        assert_eq!(ada.greeting(), "Hello, Ada!");
        assert_eq!(ada.name, "Ada");
    }

    #[test]
    fn rename() {
        let mut ada = Person {
            name: String::from("Ada"),
        };
        ada.rename("Grace");
        assert_eq!(ada.name, "Grace");
        assert_eq!(ada.greeting(), "Hello, Grace!");
    }

    #[test]
    fn into_name() {
        let ada = Person {
            name: String::from("Ada"),
        };
        let name = ada.into_name();
        assert_eq!(name, "Ada");
    }

    #[test]
    fn new_person() {
        let ada = Person::new("Ada");
        assert_eq!(ada.greeting(), "Hello, Ada!");
        assert_eq!(ada.name, "Ada");
    }

    #[test]
    fn try_new_ok_and_err() {
        let ada = Person::try_new(" Ada ").unwrap();
        assert_eq!(ada.name, "Ada");
        assert_eq!(Person::try_new("   "), Err("name is empty"));
    }

    #[test]
    fn greet_checked_both() {
        assert_eq!(greet_checked(" Ada "), "Hello, Ada!");
        assert_eq!(greet_checked("   "), "cannot greet: name is empty");
    }

    #[test]
    fn try_greet_ok_and_err() {
        assert_eq!(try_greet(" Ada ").unwrap(), "Hello, Ada!");
        assert_eq!(try_greet("   "), Err("name is empty"));
    }

    #[test]
    fn try_greet_len_counts_the_message() {
        assert_eq!(try_greet_len(" Ada ").unwrap(), "Hello, Ada!");
        assert_eq!(try_greet_len("   "), Err("name is empty".len()));
    }

    #[test]
    fn try_greet_upper_ok() {
        assert_eq!(try_greet_upper(" Ada ").unwrap(), "HELLO, ADA!");
        assert_eq!(try_greet_upper("   "), Err("name is empty"));
    }

    #[test]
    fn short_name_limit() {
        assert_eq!(try_greet_short(" Ada ", 3).unwrap(), "Hello, Ada!");
        assert_eq!(try_greet_short("   ", 3), Err("name is empty"));
        assert_eq!(try_greet_short("Grace", 3), Err("name is too long"));
    }

    #[test]
    fn fallback_name() {
        assert_eq!(try_greet_or(" Ada ", "   ").unwrap(), "Hello, Ada!");
        assert_eq!(try_greet_or("   ", " Grace ").unwrap(), "Hello, Grace!");
        assert_eq!(try_greet_or("   ", "   "), Err("name is empty"));
    }

    #[test]
    fn wave_when_blank() {
        assert_eq!(greet_or_wave(" Ada "), "Hello, Ada!");
        assert_eq!(greet_or_wave("   "), "Hello!");
    }

    #[test]
    fn explain_when_blank() {
        assert_eq!(greet_or_explain(" Ada "), "Hello, Ada!");
        assert_eq!(greet_or_explain("   "), "cannot greet: name is empty");
    }

    #[test]
    fn one_greeting_in_a_vec() {
        let mut expected = Vec::new();
        expected.push(String::from("Hello, Ada!"));
        assert_eq!(push_greeting("Ada"), expected);
    }

    #[test]
    fn both_names() {
        let mut expected = Vec::new();
        expected.push(String::from("Hello, Ada!"));
        expected.push(String::from("Hello, Grace!"));
        assert_eq!(greet_both("Ada", "Grace"), expected);
    }

    #[test]
    fn all_names_and_empty() {
        let mut expected = Vec::new();
        expected.push(String::from("Hello, Ada!"));
        expected.push(String::from("Hello, Grace!"));
        expected.push(String::from("Hello, Lin!"));
        assert_eq!(greet_all(&["Ada", "Grace", "Lin"]), expected);
        let empty: Vec<String> = Vec::new();
        assert_eq!(greet_all(&[]), empty);
    }

    #[test]
    fn at_index() {
        let names = ["Ada", "Grace"];
        assert_eq!(greet_at(&names, 0), Some(String::from("Hello, Ada!")));
        assert_eq!(greet_at(&names, 1), Some(String::from("Hello, Grace!")));
        assert_eq!(greet_at(&names, 2), None);
        assert_eq!(names, ["Ada", "Grace"]);
    }

    #[test]
    fn nth() {
        let names = ["Ada", "Grace"];
        assert_eq!(greet_nth(&names, 1), "Hello, Grace!");
        assert_eq!(names, ["Ada", "Grace"]);
    }

    #[test]
    #[should_panic]
    fn nth_panics_past_the_end() {
        let _ = greet_nth(&["Ada"], 1);
    }

    #[test]
    fn range() {
        let names = ["Ada", "Grace", "Lin"];
        let mut expected = Vec::new();
        expected.push(String::from("Hello, Grace!"));
        expected.push(String::from("Hello, Lin!"));
        assert_eq!(greet_range(&names, 1, 3), expected);
        let empty: Vec<String> = Vec::new();
        assert_eq!(greet_range(&names, 1, 1), empty);
        assert_eq!(names, ["Ada", "Grace", "Lin"]);
    }

    #[test]
    fn each_matches_all() {
        let names = ["Ada", "Grace"];
        assert_eq!(greet_each(&names), greet_all(&names));
        let empty: Vec<String> = Vec::new();
        assert_eq!(greet_each(&[]), empty);
        assert_eq!(names, ["Ada", "Grace"]);
    }

    #[test]
    fn skip_blanks() {
        assert_eq!(
            greet_filled(&[" Ada ", "  ", "Grace"]),
            vec!["Hello, Ada!".to_string(), "Hello, Grace!".to_string()]
        );
        assert!(greet_filled(&["  ", ""]).is_empty());
    }

    #[test]
    fn kept_matches_filled() {
        let names = [" Ada ", "  ", "Grace"];
        assert_eq!(greet_kept(&names), greet_filled(&names));
        assert!(greet_kept(&["", "  "]).is_empty());
    }

    #[test]
    fn numbered() {
        assert_eq!(
            greet_numbered(&["Ada", "Grace"]),
            vec![
                (0, "Hello, Ada!".to_string()),
                (1, "Hello, Grace!".to_string())
            ]
        );
        assert!(greet_numbered(&[]).is_empty());
    }

    #[test]
    fn find_grace() {
        let names = ["Ada", "Grace", "Grace"];
        assert_eq!(find_name(&names, "Grace"), Some(1));
        assert_eq!(find_name(&names, "Ada"), Some(0));
        assert_eq!(find_name(&names, "Lin"), None);
    }

    #[test]
    fn every_name_fits() {
        assert!(all_short(&["Ada", "Grace"], 5));
        assert!(!all_short(&["Ada", "Grace"], 4));
        assert!(all_short(&[], 0));
    }

    #[test]
    fn one_name_too_long() {
        assert!(any_long(&["Ada", "Grace"], 4));
        assert!(!any_long(&["Ada", "Grace"], 5));
        assert!(!any_long(&[], 0));
    }

    #[test]
    fn first_long_name() {
        assert_eq!(
            greet_long(&["Ada", "Grace", "Lin"], 4),
            Some("Hello, Grace!".to_string())
        );
        assert_eq!(greet_long(&["Ada", "Grace"], 5), None);
        assert_eq!(greet_long(&[], 0), None);
    }

    #[test]
    fn lengths_add_up() {
        assert_eq!(total_len(&["Ada", "Grace"]), 8);
        assert_eq!(total_len(&[]), 0);
    }

    #[test]
    fn first_few() {
        assert_eq!(
            greet_first(&["Ada", "Grace", "Lin"], 2),
            vec!["Hello, Ada!".to_string(), "Hello, Grace!".to_string()]
        );
        assert_eq!(greet_first(&["Ada"], 5), vec!["Hello, Ada!".to_string()]);
        assert!(greet_first(&["Ada", "Grace"], 0).is_empty());
    }

    #[test]
    fn after_the_first() {
        assert_eq!(
            greet_rest(&["Ada", "Grace", "Lin"], 1),
            vec!["Hello, Grace!".to_string(), "Hello, Lin!".to_string()]
        );
        assert!(greet_rest(&["Ada"], 5).is_empty());
        assert_eq!(
            greet_rest(&["Ada", "Grace"], 0),
            greet_all(&["Ada", "Grace"])
        );
    }

    #[test]
    fn last_name_first() {
        assert_eq!(
            greet_backwards(&["Ada", "Grace", "Lin"]),
            vec![
                "Hello, Lin!".to_string(),
                "Hello, Grace!".to_string(),
                "Hello, Ada!".to_string()
            ]
        );
        assert!(greet_backwards(&[]).is_empty());
    }

    #[test]
    fn titles_with_names() {
        assert_eq!(
            greet_with(&["Dr", "Ms"], &["Ada", "Grace", "Lin"]),
            vec!["Hello, Dr Ada!".to_string(), "Hello, Ms Grace!".to_string()]
        );
        assert!(greet_with(&[], &["Ada"]).is_empty());
    }

    #[test]
    fn one_list_then_the_other() {
        assert_eq!(
            greet_then(&["Ada"], &["Grace", "Lin"]),
            vec![
                "Hello, Ada!".to_string(),
                "Hello, Grace!".to_string(),
                "Hello, Lin!".to_string()
            ]
        );
        assert_eq!(greet_then(&[], &["Ada"]), vec!["Hello, Ada!".to_string()]);
    }

    #[test]
    fn words_from_each_line() {
        assert_eq!(
            greet_words(&["Ada Grace", "  Lin"]),
            vec![
                "Hello, Ada!".to_string(),
                "Hello, Grace!".to_string(),
                "Hello, Lin!".to_string()
            ]
        );
        assert!(greet_words(&["  ", ""]).is_empty());
    }

    #[test]
    fn short_and_long_names() {
        let (short, long) = split_by_len(&["Ada", "Grace", "Lin"], 3);
        assert_eq!(short, vec!["Ada".to_string(), "Lin".to_string()]);
        assert_eq!(long, vec!["Grace".to_string()]);
        let (short, long) = split_by_len(&[] as &[&str], 3);
        assert!(short.is_empty());
        assert!(long.is_empty());
    }
}
