use chrono::NaiveDate;
use pdf_extract;
use std::collections::HashMap;

fn main() {
    let mut map: HashMap<String, Vec<(NaiveDate, f64)>> = HashMap::new();
    let dir = std::fs::read_dir("labs").expect("Failed to read labs directory");

    for file in dir {
        if let Ok(f) = file {
            match pdf_extract::extract_text(f.path()) {
                Ok(text) => process_file(&mut map, text),
                Err(e) => eprintln!("Failed to parse file {:#?}: {}", f.path(), e),
            }
        }
    }

    std::fs::write("results.txt", format!("{:#?}", map)).expect("Failed to write results");
    println!("Wrote results to results.txt");
}

fn process_file(map: &mut HashMap<String, Vec<(NaiveDate, f64)>>, text: String) {
    let mut date = NaiveDate::MIN;

    if let Some(datetime_char_index) = text.find("Collection Date/Time: ") {
        let datetime_char_offset = String::from("Collection Date/Time: ").len();
        let begin = datetime_char_index + datetime_char_offset;
        let collection_date = &text[begin..begin + 10];
        date = NaiveDate::parse_from_str(collection_date, "%m/%d/%Y").unwrap();
    } else if let Some(datetime_char_index) = text.find("COLLECTED: ") {
        let datetime_char_offset = String::from("COLLECTED: ").len();
        let begin = datetime_char_index + datetime_char_offset;
        let collection_date = &text[begin..begin + 10];

        match NaiveDate::parse_from_str(collection_date, "%m/%d/%Y") {
            Ok(d) => date = d,
            Err(e) => {
                eprintln!("Failed to parse {} into date: {}", collection_date, e);
                return;
            }
        }
    }

    for line in text.lines() {
        if line.contains(" Final ") && line.contains(" / ")
            || (line.trim().chars().last().unwrap_or_default().is_digit(10)
                && line.trim().len() > 22)
        {
            let key = get_key(String::from(line)).trim().to_string();
            let value = get_value(tokenize(line));
            let results_vec: &mut Vec<(NaiveDate, f64)> =
                map.entry(key).or_insert_with(|| Vec::new());

            results_vec.push((date, value));
        }
    }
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
