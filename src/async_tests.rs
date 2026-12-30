use toli::async_tool;

/// A custom struct to be returned by an async tool.
#[derive(Debug, PartialEq)]
pub struct AsyncOperationResult {
    pub id: u32,
    pub status: String,
    pub processed_data_len: usize,
}

/// An async tool that simulates fetching data from a remote source.
///
/// Parameters:
/// - query: The search query to use for fetching data.
/// - delay_ms: An optional delay in milliseconds to simulate network latency.
#[async_tool]
pub async fn fetch_remote_data(query: String, delay_ms: Option<u64>) -> String {
    if let Some(delay) = delay_ms {
        tokio::time::sleep(tokio::time::Duration::from_millis(delay)).await;
    }
    format!(
        "Fetched data for '{}' after {}ms delay.",
        query,
        delay_ms.unwrap_or(0)
    )
}

/// An async tool that processes a list of numbers.
///
/// Parameters:
/// - numbers: A comma-separated string of numbers to process.
/// - operation: The operation to perform ("sum" or "product").
#[async_tool]
pub async fn process_numbers_async(numbers: String, operation: String) -> String {
    tokio::time::sleep(tokio::time::Duration::from_millis(50)).await; // Simulate work

    let nums: Vec<i32> = numbers
        .split(',')
        .filter_map(|s| s.trim().parse().ok())
        .collect();

    match operation.as_str() {
        "sum" => {
            let sum: i32 = nums.iter().sum();
            format!("The sum of {:?} is {}", nums, sum)
        }
        "product" => {
            let product: i32 = nums.iter().product();
            format!("The product of {:?} is {}", nums, product)
        }
        _ => "Unsupported operation".to_string(),
    }
}

/// An async tool that performs a complex operation and returns a structured result.
///
/// Parameters:
/// - operation_id: A unique identifier for the operation.
/// - data_input: The input string data to be processed.
/// - success: Whether the operation is expected to succeed.
#[async_tool]
pub async fn perform_complex_async_operation(
    operation_id: u32,
    data_input: String,
    success: bool,
) -> AsyncOperationResult {
    tokio::time::sleep(tokio::time::Duration::from_millis(150)).await; // Simulate complex async work

    let status = if success { "completed" } else { "failed" }.to_string();
    let processed_data_len = data_input.len() * 2; // Simulate some processing

    AsyncOperationResult {
        id: operation_id,
        status,
        processed_data_len,
    }
}

/// An async tool that processes a list of integers.
///
/// Parameters:
/// - numbers: A list of integer values.
#[async_tool]
pub async fn async_process_integers(numbers: Vec<i32>) -> i32 {
    tokio::time::sleep(tokio::time::Duration::from_millis(10)).await; // Simulate work
    numbers.iter().sum()
}

/// An async tool that concatenates a list of strings.
///
/// Parameters:
/// - words: A list of strings to concatenate.
/// - separator: The string to use as a separator.
#[async_tool]
pub async fn async_concatenate_strings(words: Vec<String>, separator: String) -> String {
    tokio::time::sleep(tokio::time::Duration::from_millis(10)).await; // Simulate work
    words.join(&separator)
}

/// An async tool that checks if all booleans in a list are true.
///
/// Parameters:
/// - flags: A list of boolean flags.
#[async_tool]
pub async fn async_check_all_true(flags: Vec<bool>) -> bool {
    tokio::time::sleep(tokio::time::Duration::from_millis(10)).await; // Simulate work
    flags.iter().all(|&f| f)
}

#[cfg(test)]
mod tests {
    use super::*;
    use toli::ArgumentType;
    use toli::IAAsyncTool;

    #[tokio::test]
    async fn test_fetch_remote_data_tool() {
        let tool = FetchRemoteDataTool;
        let description = tool.get_description();
        assert_eq!(description.name, "fetch_remote_data");
        assert!(description
            .description
            .contains("fetching data from a remote source"));
        assert_eq!(description.arguments.len(), 2);

        // Test with required argument and default optional
        let json_args = r#"{"query": "Rust programming"}"#.to_string();
        let result = tool.call(json_args).await.unwrap();
        assert!(result.contains("Fetched data for 'Rust programming' after 0ms delay."));

        // Test with both arguments
        let json_args_with_delay = r#"{"query": "Async Rust", "delay_ms": 100}"#.to_string();
        let result_with_delay = tool.call(json_args_with_delay).await.unwrap();
        assert!(result_with_delay.contains("Fetched data for 'Async Rust' after 100ms delay."));
    }

    #[tokio::test]
    async fn test_process_numbers_async_tool() {
        let tool = ProcessNumbersAsyncTool;
        let description = tool.get_description();
        assert_eq!(description.name, "process_numbers_async");
        assert!(description
            .description
            .contains("processes a list of numbers"));
        assert_eq!(description.arguments.len(), 2);

        // Test sum operation
        let json_args_sum = r#"{"numbers": "1,2,3,4,5", "operation": "sum"}"#.to_string();
        let result_sum = tool.call(json_args_sum).await.unwrap();
        assert_eq!(result_sum, "The sum of [1, 2, 3, 4, 5] is 15");

        // Test product operation
        let json_args_product = r#"{"numbers": "1,2,3,4,5", "operation": "product"}"#.to_string();
        let result_product = tool.call(json_args_product).await.unwrap();
        assert_eq!(result_product, "The product of [1, 2, 3, 4, 5] is 120");

        // Test unsupported operation
        let json_args_unsupported = r#"{"numbers": "1,2", "operation": "divide"}"#.to_string();
        let result_unsupported = tool.call(json_args_unsupported).await.unwrap();
        assert_eq!(result_unsupported, "Unsupported operation");
    }

    #[tokio::test]
    async fn test_perform_complex_async_operation_tool() {
        let tool = PerformComplexAsyncOperationTool;
        let description = tool.get_description();

        assert_eq!(description.name, "perform_complex_async_operation");
        assert!(description
            .description
            .contains("performs a complex operation and returns a structured result."));
        assert_eq!(description.arguments.len(), 3);

        let op_id_arg = description.arguments.get("operation_id").unwrap();
        assert_eq!(op_id_arg.name, "operation_id");
        assert!(matches!(op_id_arg.arg_type, ArgumentType::U32));
        assert!(op_id_arg.required);

        let data_input_arg = description.arguments.get("data_input").unwrap();
        assert_eq!(data_input_arg.name, "data_input");
        assert!(matches!(data_input_arg.arg_type, ArgumentType::Text));
        assert!(data_input_arg.required);

        let success_arg = description.arguments.get("success").unwrap();
        assert_eq!(success_arg.name, "success");
        assert!(matches!(success_arg.arg_type, ArgumentType::Boolean));
        assert!(success_arg.required);

        // Test successful operation
        let json_args_success =
            r#"{"operation_id": 101, "data_input": "some_data", "success": true}"#.to_string();
        let result_success = tool.call(json_args_success).await.unwrap();
        assert_eq!(
            result_success,
            AsyncOperationResult {
                id: 101,
                status: "completed".to_string(),
                processed_data_len: "some_data".len() * 2,
            }
        );

        // Test failed operation
        let json_args_failure =
            r#"{"operation_id": 102, "data_input": "another_data", "success": false}"#.to_string();
        let result_failure = tool.call(json_args_failure).await.unwrap();
        assert_eq!(
            result_failure,
            AsyncOperationResult {
                id: 102,
                status: "failed".to_string(),
                processed_data_len: "another_data".len() * 2,
            }
        );
    }

    // --- New tests for Vec<T> arguments with async_tool ---

    #[tokio::test]
    async fn test_async_macro_description_vec_i32() {
        let tool = AsyncProcessIntegersTool;
        let desc = tool.get_description();

        assert_eq!(desc.name, "async_process_integers");
        assert!(desc
            .description
            .contains("An async tool that processes a list of integers."));
        assert_eq!(desc.arguments.len(), 1);

        let numbers_arg = desc.arguments.get("numbers").unwrap();
        assert_eq!(numbers_arg.name, "numbers");
        assert_eq!(numbers_arg.description, "A list of integer values.");
        assert!(
            matches!(numbers_arg.arg_type, ArgumentType::Vec(ref box_type) if **box_type == ArgumentType::I32)
        );
        assert!(numbers_arg.required);
    }

    #[tokio::test]
    async fn test_async_macro_call_vec_i32() {
        let tool = AsyncProcessIntegersTool;
        let json_args_string = "{\"numbers\": [10, 20, 30]}".to_string();
        let result = tool.call(json_args_string).await.unwrap();
        assert_eq!(result, 60);

        let json_args_string_empty = "{\"numbers\": []}".to_string();
        let result_empty = tool.call(json_args_string_empty).await.unwrap();
        assert_eq!(result_empty, 0);
    }

    #[tokio::test]
    async fn test_async_macro_description_vec_string() {
        let tool = AsyncConcatenateStringsTool;
        let desc = tool.get_description();

        assert_eq!(desc.name, "async_concatenate_strings");
        assert!(desc
            .description
            .contains("An async tool that concatenates a list of strings."));
        assert_eq!(desc.arguments.len(), 2);

        let words_arg = desc.arguments.get("words").unwrap();
        assert_eq!(words_arg.name, "words");
        assert_eq!(words_arg.description, "A list of strings to concatenate.");
        assert!(
            matches!(words_arg.arg_type, ArgumentType::Vec(ref box_type) if **box_type == ArgumentType::Text)
        );
        assert!(words_arg.required);

        let separator_arg = desc.arguments.get("separator").unwrap();
        assert_eq!(separator_arg.name, "separator");
        assert_eq!(
            separator_arg.description,
            "The string to use as a separator."
        );
        assert!(matches!(separator_arg.arg_type, ArgumentType::Text));
        assert!(separator_arg.required);
    }

    #[tokio::test]
    async fn test_async_macro_call_vec_string() {
        let tool = AsyncConcatenateStringsTool;
        let json_args_string =
            r#"{"words": ["hello", "async", "world"], "separator": " "}"#.to_string();
        let result = tool.call(json_args_string).await.unwrap();
        assert_eq!(result, "hello async world");

        let json_args_string_empty = r#"{"words": [], "separator": "-"}"#.to_string();
        let result_empty = tool.call(json_args_string_empty).await.unwrap();
        assert_eq!(result_empty, "");
    }

    #[tokio::test]
    async fn test_async_macro_description_vec_bool() {
        let tool = AsyncCheckAllTrueTool;
        let desc = tool.get_description();

        assert_eq!(desc.name, "async_check_all_true");
        assert!(desc
            .description
            .contains("An async tool that checks if all booleans in a list are true."));
        assert_eq!(desc.arguments.len(), 1);

        let flags_arg = desc.arguments.get("flags").unwrap();
        assert_eq!(flags_arg.name, "flags");
        assert_eq!(flags_arg.description, "A list of boolean flags.");
        assert!(
            matches!(flags_arg.arg_type, ArgumentType::Vec(ref box_type) if **box_type == ArgumentType::Boolean)
        );
        assert!(flags_arg.required);
    }

    #[tokio::test]
    async fn test_async_macro_call_vec_bool() {
        let tool = AsyncCheckAllTrueTool;
        let json_args_string_all_true = r#"{"flags": [true, true, true]}"#.to_string();
        let result_all_true = tool.call(json_args_string_all_true).await.unwrap();
        assert!(result_all_true);

        let json_args_string_some_false = r#"{"flags": [true, false, true]}"#.to_string();
        let result_some_false = tool.call(json_args_string_some_false).await.unwrap();
        assert!(!result_some_false);

        let json_args_string_empty = r#"{"flags": []}"#.to_string();
        let result_empty = tool.call(json_args_string_empty).await.unwrap();
        assert!(result_empty); // All true for an empty list
    }
}
