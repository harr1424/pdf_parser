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
    // 1. Define the Backend (e.g., a PNG file)
    let root_area = BitMapBackend::new("multi_plot.png", (1024, 768)).into_drawing_area();
    root_area.fill(&WHITE)?;

    // Determine the number of plots (rows) and columns (we'll use 1 column for simplicity)
    let num_plots = data.len();
    let num_cols = 1;

    // 2. Create Drawing Areas - split the main area evenly
    let mut areas = root_area.split_evenly((num_plots, num_cols));

    // 3. Iterate and Plot
    for ((key, series), area) in data.iter().zip(areas.iter_mut()) {
        if series.is_empty() {
            continue;
        }

        // a. Find min/max bounds for axes
        let min_date = series.iter().map(|(d, _)| *d).min().unwrap();
        let max_date = series.iter().map(|(d, _)| *d).max().unwrap();
        let min_val = series.iter().map(|(_, v)| *v).fold(f64::INFINITY, f64::min);
        let max_val = series
            .iter()
            .map(|(_, v)| *v)
            .fold(f64::NEG_INFINITY, f64::max);

        // Add some padding to the y-axis
        let y_range = max_val - min_val;
        let y_min = min_val - y_range * 0.1;
        let y_max = max_val + y_range * 0.1;

        // b. Create a Chart Context
        let mut chart = ChartBuilder::on(area)
            .caption(format!("Series: {}", key), ("sans-serif", 20).into_font())
            .margin(10)
            .x_label_area_size(40) // Space for dates
            .y_label_area_size(50)
            // c. Configure the X-axis for NaiveDate and Y-axis for f64
            .build_cartesian_2d(min_date..max_date, y_min..y_max)?;

        chart
            .configure_mesh()
            .x_desc("Date")
            .y_desc("Value")
            .draw()?;

        // d. Draw the data as a LineSeries
        chart
            .draw_series(LineSeries::new(
                series.iter().map(|(d, v)| (*d, *v)), // Data points (NaiveDate, f64)
                &BLUE,
            ))?
            .label(key.clone())
            .legend(|(x, y)| PathElement::new(vec![(x, y), (x + 20, y)], &BLUE));
    }

    // Finalize the drawing
    root_area.present()?;
    println!("Plot created successfully: multi_plot.png");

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
