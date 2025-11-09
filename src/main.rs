use chrono::NaiveDate;
use pdf_extract;
use plotters::prelude::*;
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

    match plot_data(&map) {
        Ok(_) => std::process::exit(0),
        Err(e) => eprintln!("{}", e),
    }
}

fn plot_data(
    data: &HashMap<String, Vec<(NaiveDate, f64)>>,
) -> Result<(), Box<dyn std::error::Error>> {
    for key in data.keys() {
        let normalized_key: String = key
            .chars()
            .map(|c| if c.is_alphanumeric() { c } else { '_' })
            .collect();
        let path = format!("plots/{}.png", normalized_key);
        let root_area = BitMapBackend::new(&path, (1024, 768)).into_drawing_area();
        root_area.fill(&WHITE)?;

        let values = data.get(key);
        if values.is_some() {
            let mut sorted_values = values.unwrap().clone();
            sorted_values.sort_by_key(|(date, _)| *date);
            
            let min_date = sorted_values.iter().map(|(d, _)| *d).min().unwrap();
            let max_date = sorted_values.iter().map(|(d, _)| *d).max().unwrap();
            let min_val = sorted_values
                .iter()
                .map(|(_, v)| *v)
                .fold(f64::INFINITY, f64::min);
            let max_val = sorted_values
                .iter()
                .map(|(_, v)| *v)
                .fold(f64::NEG_INFINITY, f64::max);
            let y_range = max_val - min_val;
            let y_min = min_val - y_range * 0.1;
            let y_max = max_val + y_range * 0.1;

            let mut chart = ChartBuilder::on(&root_area)
                .caption(format!("{}", key), ("sans-serif", 20).into_font())
                .margin(10)
                .x_label_area_size(40)
                .y_label_area_size(50)
                .build_cartesian_2d(min_date..max_date, y_min..y_max)?;

            chart
                .configure_mesh()
                .x_desc("Date")
                .y_desc("Value")
                .draw()?;

            chart
                .draw_series(LineSeries::new(
                    sorted_values.iter().map(|(d, v)| (*d, *v)),
                    &BLUE,
                ))?
                .label(key.clone())
                .legend(|(x, y)| PathElement::new(vec![(x, y), (x + 20, y)], &BLUE));

            match root_area.present() {
                Ok(_) => continue, 
                Err(e) => eprintln!("Error writing {}: {}", normalized_key, e),
            }
        } else {
            continue;
        }
    }

    Ok(())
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
