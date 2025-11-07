use chrono::NaiveDate;
use pdf_extract;
use std::collections::HashMap;

fn main() {
    let text = pdf_extract::extract_text("walk-in-lab.pdf").unwrap();
    println!("{}", text);

    let datetime_char_index = text.find("Collection Date/Time: ").unwrap();
    let datetime_char_offset = String::from("Collection Date/Time: ").len();
    let begin = datetime_char_index + datetime_char_offset;
    let collection_date = &text[begin..begin + 10];
    let date = NaiveDate::parse_from_str(collection_date, "%m/%d/%Y").unwrap();

    println!("{:#?}", date);

    let mut map: HashMap<String, Vec<(NaiveDate, f64)>> = HashMap::new();

    for line in text.lines() {
        if line.contains(" Final ") && line.contains(" / ") {
            let key = get_key(String::from(line)).trim().to_string();
            let value = get_value(tokenize(line));
            let results_vec: &mut Vec<(NaiveDate, f64)> =
                map.entry(key).or_insert_with(|| Vec::new());

            results_vec.push((date, value));
        }
    }

    println!("{:#?}", map);

    // let text = pdf_extract::extract_text("access-lab.pdf").unwrap();
    // print!("{}", text);
}

fn tokenize(line: &str) -> Vec<String> {
    line.split(" ").map(|s| s.to_string()).collect()
}

fn get_key(line: String) -> String {
    line.chars().take_while(|c| !c.is_numeric()).collect()
}

fn get_value(tokens: Vec<String>) -> f64 {
    tokens
        .into_iter()
        .filter_map(|t| t.parse::<f64>().ok())
        .next()
        .unwrap_or(0.0)
}
