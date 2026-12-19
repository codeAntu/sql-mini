use std::path::PathBuf;
use std::fs;

use crate::{Projection, Query};

pub fn table_path(name: &str) -> PathBuf {
    let name = name.to_ascii_lowercase();
    let file = if name.ends_with(".csv") {
        name
    } else {
        format!("{name}.csv")
    };
    PathBuf::from("tables").join(file)
}

pub fn table_exists(name: &str) -> bool {
    table_path(name).is_file()
}

pub fn execute_query(query: &Query) -> Result<(), String> {
    if !table_exists(&query.table) {
        return Err(format!("table not found: {}", query.table));
    }
     
     let table_columns = read_table_columns(&query.table)?;
     

     match &query.select {
        Projection::All => {}
        Projection::Columns(columns) => {
            for column in columns {
                require_column(&table_columns, column)?;
            }
        }
     }

     if let Some(condition) = &query.filter {
        require_column(&table_columns, &condition.column)?;
     }

     if let Some(order_by) = &query.order_by {
        require_column(&table_columns, order_by)?;
     }

   
     

    Ok(())
}


fn read_table_columns(name: &str) -> Result<Vec<String>, String> {
  
  let text = fs::read_to_string(table_path(name)).map_err(|e| format!("failed to read table file: {e}"))?;
  let header = text.lines().next().ok_or("empty table file")?;
  let columns = header.split(',').map(|s| s.trim().to_string()).collect();
  Ok(columns)

}


fn require_column( table_columns : &[String], name: &str) -> Result<(), String> {
     if !table_columns.iter().any(|c| c.eq_ignore_ascii_case(name)) {
        Err(format!("column not found: {name}"))
    } else {
        Ok(())
    }
}