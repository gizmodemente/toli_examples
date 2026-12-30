use serde_json::Value;
use toli::{open_ai::OpenAIToolDescriptor, tool, tool_set::IADescriptor, IATool};

/// A tool to manage a list of items.
///
/// Parameters:
/// - items: A list of strings representing the items.
/// - max_count: The maximum number of items allowed.
/// - active: Whether the list is currently active.
#[tool]
fn manage_items(items: Vec<String>, max_count: u32, active: bool) -> String {
    format!(
        "Managed {} items (max: {}), active: {}",
        items.len(),
        max_count,
        active
    )
}

/// A tool to calculate statistics for a list of numbers.
///
/// Parameters:
/// - data: A list of floating-point numbers.
/// - name: An optional name for the data set.
#[tool]
fn calculate_stats(data: Vec<f64>, name: Option<String>) -> String {
    let sum: f64 = data.iter().sum();
    let avg = if data.is_empty() {
        0.0
    } else {
        sum / data.len() as f64
    };
    match name {
        Some(n) => format!("Stats for {}: Sum = {}, Avg = {}", n, sum, avg),
        None => format!("Stats: Sum = {}, Avg = {}", sum, avg),
    }
}

#[test]
fn test_openai_descriptor_vec_string() {
    let tool_instance = ManageItemsTool;
    let ia_tool_def = tool_instance.get_description();
    let openai_descriptor = OpenAIToolDescriptor::from_ai_tool_definition(ia_tool_def);

    let generated_json: Value = serde_json::to_value(&openai_descriptor).unwrap();

    // Assert top-level fields
    assert_eq!(generated_json["name"], "manage_items");
    assert_eq!(
        generated_json["description"],
        "A tool to manage a list of items."
    );

    // Assert parameters object
    let parameters = generated_json["parameters"].as_object().unwrap();
    assert_eq!(parameters["type"], "object");

    // Assert properties
    let properties = parameters["properties"].as_object().unwrap();
    assert_eq!(properties.len(), 3);

    // Assert 'items' property
    let items_prop = properties["items"].as_object().unwrap();
    assert_eq!(items_prop["type"], "array");
    assert_eq!(
        items_prop["description"],
        "A list of strings representing the items."
    );
    assert_eq!(items_prop["items"]["type"], "string");

    // Assert 'max_count' property
    let max_count_prop = properties["max_count"].as_object().unwrap();
    assert_eq!(max_count_prop["type"], "integer");
    assert_eq!(
        max_count_prop["description"],
        "The maximum number of items allowed."
    );

    // Assert 'active' property
    let active_prop = properties["active"].as_object().unwrap();
    assert_eq!(active_prop["type"], "boolean");
    assert_eq!(
        active_prop["description"],
        "Whether the list is currently active."
    );

    // Assert 'required' array (order-independent)
    let mut generated_required: Vec<String> = parameters["required"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap().to_string())
        .collect();
    generated_required.sort(); // Sort to make comparison order-independent

    let mut expected_required = vec![
        "items".to_string(),
        "max_count".to_string(),
        "active".to_string(),
    ];
    expected_required.sort(); // Sort expected as well

    assert_eq!(generated_required, expected_required);
}

#[test]
fn test_openai_descriptor_vec_f64_and_optional() {
    let tool_instance = CalculateStatsTool;
    let ia_tool_def = tool_instance.get_description();
    let openai_descriptor = OpenAIToolDescriptor::from_ai_tool_definition(ia_tool_def);

    let generated_json: Value = serde_json::to_value(&openai_descriptor).unwrap();

    // Assert top-level fields
    assert_eq!(generated_json["name"], "calculate_stats");
    assert_eq!(
        generated_json["description"],
        "A tool to calculate statistics for a list of numbers."
    );

    // Assert parameters object
    let parameters = generated_json["parameters"].as_object().unwrap();
    assert_eq!(parameters["type"], "object");

    // Assert properties
    let properties = parameters["properties"].as_object().unwrap();
    assert_eq!(properties.len(), 2);

    // Assert 'data' property
    let data_prop = properties["data"].as_object().unwrap();
    assert_eq!(data_prop["type"], "array");
    assert_eq!(
        data_prop["description"],
        "A list of floating-point numbers."
    );
    assert_eq!(data_prop["items"]["type"], "number");

    // Assert 'name' property
    let name_prop = properties["name"].as_object().unwrap();
    assert_eq!(name_prop["type"], "string");
    assert_eq!(
        name_prop["description"],
        "An optional name for the data set."
    );

    // Assert 'required' array (order-independent)
    let mut generated_required: Vec<String> = parameters["required"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap().to_string())
        .collect();
    generated_required.sort(); // Sort to make comparison order-independent

    let mut expected_required = vec!["data".to_string()];
    expected_required.sort(); // Sort expected as well

    assert_eq!(generated_required, expected_required);
}
