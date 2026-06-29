#[cfg(test)]
mod tests {
    use std::collections::HashMap;
    use toli::{ArgumentType, IATool, WrappedData, WrappedInt, tool};

    /// This is a test function.
    /// It takes a number and a text.
    ///
    /// Parameters:
    /// - num_arg: A number argument.
    /// - text_arg: A text argument.
    #[tool]
    fn test_function_with_args(num_arg: i64, text_arg: String) -> String {
        format!("Num: {}, Text: {}", num_arg, text_arg)
    }

    /// This is a function with no parameters.
    #[tool]
    fn test_function_no_args() -> bool {
        true
    }

    /// Function with mixed types and some missing arg descriptions.
    ///
    /// Parameters:
    /// - int_val: An integer value.
    /// - bool_val: A boolean value.
    #[tool]
    fn test_mixed_args(int_val: i64, float_val: f64, bool_val: bool, string_val: String) -> f64 {
        (int_val as f64) + float_val + (if bool_val { 1.0 } else { 0.0 }) + (string_val.len() as f64)
    }

    /// Test function with various integer types.
    ///
    /// Parameters:
    /// - small_signed: An i8 value.
    /// - medium_unsigned: A u32 value.
    /// - large_signed: An i64 value.
    #[tool]
    fn test_various_int_types(small_signed: i8, medium_unsigned: u32, large_signed: i64) -> i64 {
        small_signed as i64 + medium_unsigned as i64 + large_signed
    }

    /// This function has a main description, then some ignorable sections,
    /// and then a parameter description.
    ///
    /// This is a continuation of the main description.
    ///
    /// # Examples
    /// ```
    /// let result = example_function(10);
    /// assert_eq!(result, 20);
    /// ```
    ///
    /// # Panics
    /// This function might panic if input is negative.
    ///
    /// Parameters:
    /// - input_value: The value to process.
    ///
    /// # Errors
    /// This function can return an error if something goes wrong.
    ///
    /// # Safety
    /// This function is unsafe because it uses FFI.
    #[tool]
    fn test_function_with_ignorable_docs(input_value: i64) -> i64 {
        input_value * 2
    }

    // --- New custom struct and tool ---
    #[derive(Debug, PartialEq)] // Derive PartialEq for assertions in tests
    pub struct MyCustomResult { // Made public to avoid "can't leak private type" error
        id: u32,
        message: String,
        is_success: bool,
    }

    /// A tool that generates a custom result struct.
    ///
    /// Parameters:
    /// - input_id: An identifier for the result.
    /// - input_message: A message to include in the result.
    /// - success_status: Whether the operation was successful.
    #[tool]
    fn get_custom_result(input_id: u32, input_message: String, success_status: bool) -> MyCustomResult {
        MyCustomResult {
            id: input_id,
            message: format!("Processed: {}", input_message),
            is_success: success_status,
        }
    }
    // --- End new custom struct and tool ---


    #[test]
    fn test_macro_description_with_args() {
        let tool = TestFunctionWithArgsTool; // Updated struct name
        let desc = tool.get_description();

        assert_eq!(desc.name, "test_function_with_args");
        assert!(desc.description.contains("This is a test function."));
        assert!(desc.description.contains("It takes a number and a text."));

        assert_eq!(desc.arguments.len(), 2);

        let num_arg = desc.arguments.get("num_arg").unwrap();
        assert_eq!(num_arg.name, "num_arg");
        assert_eq!(num_arg.description, "A number argument."); // Description from doc comment
        assert!(matches!(num_arg.arg_type, ArgumentType::I64));

        let text_arg = desc.arguments.get("text_arg").unwrap();
        assert_eq!(text_arg.name, "text_arg");
        assert_eq!(text_arg.description, "A text argument."); // Description from doc comment
        assert!(matches!(text_arg.arg_type, ArgumentType::Text));
    }

    #[test]
    fn test_macro_call_with_args() {
        let tool = TestFunctionWithArgsTool; // Updated struct name
        let mut args = HashMap::new();
        args.insert("num_arg".to_string(), WrappedData::Number(WrappedInt::I64(100)));
        args.insert("text_arg".to_string(), WrappedData::Text("hello".to_string()));

        let result = tool.call(args);
        assert_eq!(result, "Num: 100, Text: hello"); // Direct comparison
    }

    #[test]
    fn test_macro_description_no_args() {
        let tool = TestFunctionNoArgsTool; // Updated struct name
        let desc = tool.get_description();

        assert_eq!(desc.name, "test_function_no_args");
        // Function description is explicitly provided in doc comments
        assert_eq!(desc.description, "This is a function with no parameters.");
        assert_eq!(desc.arguments.len(), 0);
    }

    #[test]
    fn test_macro_call_no_args() {
        let tool = TestFunctionNoArgsTool; // Updated struct name
        let args = HashMap::new(); // No arguments
        let result = tool.call(args);
        assert_eq!(result, true); // Direct comparison
    }

    #[test]
    fn test_macro_mixed_args() {
        let tool = TestMixedArgsTool; // Updated struct name
        let desc = tool.get_description();

        assert_eq!(desc.name, "test_mixed_args");
        assert!(desc.description.contains("Function with mixed types and some missing arg descriptions."));
        assert_eq!(desc.arguments.len(), 4);

        let int_val = desc.arguments.get("int_val").unwrap();
        assert_eq!(int_val.description, "An integer value."); // Description from doc comment
        assert!(matches!(int_val.arg_type, ArgumentType::I64));

        let float_val = desc.arguments.get("float_val").unwrap();
        assert_eq!(float_val.description, "Float val"); // Generated description
        assert!(matches!(float_val.arg_type, ArgumentType::Float));

        let bool_val = desc.arguments.get("bool_val").unwrap();
        assert_eq!(bool_val.description, "A boolean value."); // Description from doc comment
        assert!(matches!(bool_val.arg_type, ArgumentType::Boolean));

        let string_val = desc.arguments.get("string_val").unwrap();
        assert_eq!(string_val.description, "String val"); // Generated description
        assert!(matches!(string_val.arg_type, ArgumentType::Text));

        let mut args = HashMap::new();
        args.insert("int_val".to_string(), WrappedData::Number(WrappedInt::I64(5)));
        args.insert("float_val".to_string(), WrappedData::Float(3.5));
        args.insert("bool_val".to_string(), WrappedData::Boolean(true));
        args.insert("string_val".to_string(), WrappedData::Text("test".to_string()));

        let result = tool.call(args);
        assert_eq!(result, 13.5); // Direct comparison
    }

    #[test]
    fn test_macro_description_various_int_types() {
        let tool = TestVariousIntTypesTool; // Updated struct name
        let desc = tool.get_description();

        assert_eq!(desc.name, "test_various_int_types");
        assert!(desc.description.contains("Test function with various integer types."));
        assert_eq!(desc.arguments.len(), 3);

        let small_signed = desc.arguments.get("small_signed").unwrap();
        assert_eq!(small_signed.name, "small_signed");
        assert_eq!(small_signed.description, "An i8 value."); // Description from doc comment
        assert!(matches!(small_signed.arg_type, ArgumentType::I8));

        let medium_unsigned = desc.arguments.get("medium_unsigned").unwrap();
        assert_eq!(medium_unsigned.name, "medium_unsigned");
        assert_eq!(medium_unsigned.description, "A u32 value."); // Description from doc comment
        assert!(matches!(medium_unsigned.arg_type, ArgumentType::U32));

        let large_signed = desc.arguments.get("large_signed").unwrap();
        assert_eq!(large_signed.name, "large_signed");
        assert_eq!(large_signed.description, "An i64 value."); // Description from doc comment
        assert!(matches!(large_signed.arg_type, ArgumentType::I64));
    }

    #[test]
    fn test_macro_call_various_int_types() {
        let tool = TestVariousIntTypesTool; // Updated struct name
        let mut args = HashMap::new();
        args.insert("small_signed".to_string(), WrappedData::Number(WrappedInt::I8(10)));
        args.insert("medium_unsigned".to_string(), WrappedData::Number(WrappedInt::U32(200)));
        args.insert("large_signed".to_string(), WrappedData::Number(WrappedInt::I64(3000)));

        let result = tool.call(args);
        assert_eq!(result, 10 + 200 + 3000); // Direct comparison
    }

    #[test]
    fn test_macro_description_ignoring_sections() {
        let tool = TestFunctionWithIgnorableDocsTool;
        let desc = tool.get_description();

        assert_eq!(desc.name, "test_function_with_ignorable_docs");
        // Check that ignorable sections are NOT in the description
        assert!(desc.description.contains("This function has a main description, then some ignorable sections,"));
        assert!(desc.description.contains("and then a parameter description."));
        assert!(desc.description.contains("This is a continuation of the main description."));
        assert!(!desc.description.contains("# Examples"));
        assert!(!desc.description.contains("let result = example_function(10);"));
        assert!(!desc.description.contains("# Panics"));
        assert!(!desc.description.contains("This function might panic if input is negative."));
        assert!(!desc.description.contains("# Errors"));
        assert!(!desc.description.contains("# Safety"));

        assert_eq!(desc.arguments.len(), 1);
        let input_value_arg = desc.arguments.get("input_value").unwrap();
        assert_eq!(input_value_arg.description, "The value to process.");
        assert!(matches!(input_value_arg.arg_type, ArgumentType::I64));
    }

    // --- New test for custom struct return ---
    #[test]
    fn test_macro_custom_struct_return() {
        let tool = GetCustomResultTool;
        let desc = tool.get_description();

        assert_eq!(desc.name, "get_custom_result");
        assert!(desc.description.contains("A tool that generates a custom result struct."));
        assert_eq!(desc.arguments.len(), 3);

        let input_id_arg = desc.arguments.get("input_id").unwrap();
        assert_eq!(input_id_arg.description, "An identifier for the result.");
        assert!(matches!(input_id_arg.arg_type, ArgumentType::U32));

        let input_message_arg = desc.arguments.get("input_message").unwrap();
        assert_eq!(input_message_arg.description, "A message to include in the result.");
        assert!(matches!(input_message_arg.arg_type, ArgumentType::Text));

        let success_status_arg = desc.arguments.get("success_status").unwrap();
        assert_eq!(success_status_arg.description, "Whether the operation was successful.");
        assert!(matches!(success_status_arg.arg_type, ArgumentType::Boolean));

        let mut args = HashMap::new();
        args.insert("input_id".to_string(), WrappedData::Number(WrappedInt::U32(123)));
        args.insert("input_message".to_string(), WrappedData::Text("Hello Custom!".to_string()));
        args.insert("success_status".to_string(), WrappedData::Boolean(true));

        let result = tool.call(args);
        assert_eq!(result, MyCustomResult {
            id: 123,
            message: "Processed: Hello Custom!".to_string(),
            is_success: true,
        });
    }
}