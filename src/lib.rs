#[cfg(test)]
mod async_tests;
#[cfg(test)]
mod openai_tests;

#[cfg(test)]
mod tests {
    use toli::{tool, ArgumentType, IATool, ToolError};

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
        (int_val as f64)
            + float_val
            + (if bool_val { 1.0 } else { 0.0 })
            + (string_val.len() as f64)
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
    pub struct MyCustomResult {
        // Made public to avoid "can't leak private type" error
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
    fn get_custom_result(
        input_id: u32,
        input_message: String,
        success_status: bool,
    ) -> MyCustomResult {
        MyCustomResult {
            id: input_id,
            message: format!("Processed: {}", input_message),
            is_success: success_status,
        }
    }
    // --- End new custom struct and tool ---

    /// A tool that greets a person with optional custom greeting and age.
    ///
    /// Parameters:
    /// - name: The name of the person to greet.
    /// - greeting: An optional custom greeting. If not provided, defaults to "Hello".
    /// - age: An optional age of the person. If provided, it will be included in the greeting.
    #[tool]
    fn greet_person_optional(name: String, greeting: Option<String>, age: Option<u32>) -> String {
        let final_greeting = greeting.unwrap_or_else(|| "Hello".to_string());
        match age {
            Some(a) => format!("{} {}, you are {} years old!", final_greeting, name, a),
            None => format!("{} {}!", final_greeting, name),
        }
    }

    /// A tool that processes a list of integers.
    ///
    /// Parameters:
    /// - numbers: A list of integer values.
    #[tool]
    fn process_numbers(numbers: Vec<i32>) -> i32 {
        numbers.iter().sum()
    }

    /// A tool that concatenates a list of strings.
    ///
    /// Parameters:
    /// - words: A list of strings to concatenate.
    /// - separator: The string to use as a separator.
    #[tool]
    fn concatenate_strings(words: Vec<String>, separator: String) -> String {
        words.join(&separator)
    }

    /// A tool that checks if any boolean in a list is true.
    ///
    /// Parameters:
    /// - flags: A list of boolean flags.
    #[tool]
    fn check_any_true(flags: Vec<bool>) -> bool {
        flags.iter().any(|&f| f)
    }

    /// A tool that calculates the average of a list of floating-point numbers.
    ///
    /// Parameters:
    /// - values: A list of floating-point values.
    #[tool]
    fn calculate_average(values: Vec<f64>) -> f64 {
        if values.is_empty() {
            0.0
        } else {
            values.iter().sum::<f64>() / values.len() as f64
        }
    }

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
        assert!(num_arg.required);

        let text_arg = desc.arguments.get("text_arg").unwrap();
        assert_eq!(text_arg.name, "text_arg");
        assert_eq!(text_arg.description, "A text argument."); // Description from doc comment
        assert!(matches!(text_arg.arg_type, ArgumentType::Text));
        assert!(text_arg.required);
    }

    #[test]
    fn test_macro_call_with_args() {
        let tool = TestFunctionWithArgsTool; // Updated struct name
        let json_args_string = "{\"num_arg\": 100, \
        \"text_arg\": \"hello\" }"
            .to_string();
        let result = tool.call(json_args_string).unwrap();
        assert_eq!(result, "Num: 100, Text: hello"); // Direct comparison
    }

    #[test]
    fn test_macro_call_missing_required_arg() {
        let tool = TestFunctionWithArgsTool;
        let result = tool.call(r#"{"num_arg": 100}"#.to_string());
        assert!(matches!(
            result,
            Err(ToolError::MissingArgument { name }) if name == "text_arg"
        ));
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
        let json_args_string = "{}".to_string(); // Convert to String
        let result = tool.call(json_args_string).unwrap();
        assert!(result); // Direct comparison
    }

    #[test]
    fn test_macro_mixed_args() {
        let tool = TestMixedArgsTool; // Updated struct name
        let desc = tool.get_description();

        assert_eq!(desc.name, "test_mixed_args");
        assert!(desc
            .description
            .contains("Function with mixed types and some missing arg descriptions."));
        assert_eq!(desc.arguments.len(), 4);

        let int_val = desc.arguments.get("int_val").unwrap();
        assert_eq!(int_val.description, "An integer value."); // Description from doc comment
        assert!(matches!(int_val.arg_type, ArgumentType::I64));
        assert!(int_val.required);

        let float_val = desc.arguments.get("float_val").unwrap();
        assert_eq!(float_val.description, "Float val"); // Generated description
        assert!(matches!(float_val.arg_type, ArgumentType::Float));
        assert!(float_val.required);

        let bool_val = desc.arguments.get("bool_val").unwrap();
        assert_eq!(bool_val.description, "A boolean value."); // Description from doc comment
        assert!(matches!(bool_val.arg_type, ArgumentType::Boolean));
        assert!(bool_val.required);

        let string_val = desc.arguments.get("string_val").unwrap();
        assert_eq!(string_val.description, "String val"); // Generated description
        assert!(matches!(string_val.arg_type, ArgumentType::Text));
        assert!(string_val.required);

        let json_args_string = "{\
         \"int_val\": 5,\
         \"float_val\": 3.5,\
         \"bool_val\": true,\
         \"string_val\": \"test\"\
         }"
        .to_string();
        let result = tool.call(json_args_string).unwrap();
        assert_eq!(result, 13.5); // Direct comparison
    }

    #[test]
    fn test_macro_description_various_int_types() {
        let tool = TestVariousIntTypesTool; // Updated struct name
        let desc = tool.get_description();

        assert_eq!(desc.name, "test_various_int_types");
        assert!(desc
            .description
            .contains("Test function with various integer types."));
        assert_eq!(desc.arguments.len(), 3);

        let small_signed = desc.arguments.get("small_signed").unwrap();
        assert_eq!(small_signed.name, "small_signed");
        assert_eq!(small_signed.description, "An i8 value."); // Description from doc comment
        assert!(matches!(small_signed.arg_type, ArgumentType::I8));
        assert!(small_signed.required);

        let medium_unsigned = desc.arguments.get("medium_unsigned").unwrap();
        assert_eq!(medium_unsigned.name, "medium_unsigned");
        assert_eq!(medium_unsigned.description, "A u32 value."); // Description from doc comment
        assert!(matches!(medium_unsigned.arg_type, ArgumentType::U32));
        assert!(medium_unsigned.required);

        let large_signed = desc.arguments.get("large_signed").unwrap();
        assert_eq!(large_signed.name, "large_signed");
        assert_eq!(large_signed.description, "An i64 value."); // Description from doc comment
        assert!(matches!(large_signed.arg_type, ArgumentType::I64));
        assert!(large_signed.required);
    }

    #[test]
    fn test_macro_call_various_int_types() {
        let tool = TestVariousIntTypesTool; // Updated struct name
        let json_args_string = "{ \"small_signed\": 10,\
        \"medium_unsigned\": 200,\
        \"large_signed\": 3000 }"
            .to_string(); // Convert to String
        let result = tool.call(json_args_string).unwrap();
        assert_eq!(result, 10 + 200 + 3000); // Direct comparison
    }

    #[test]
    fn test_macro_description_ignoring_sections() {
        let tool = TestFunctionWithIgnorableDocsTool;
        let desc = tool.get_description();

        assert_eq!(desc.name, "test_function_with_ignorable_docs");
        // Check that ignorable sections are NOT in the description
        assert!(desc
            .description
            .contains("This function has a main description, then some ignorable sections,"));
        assert!(desc
            .description
            .contains("and then a parameter description."));
        assert!(desc
            .description
            .contains("This is a continuation of the main description."));
        assert!(!desc.description.contains("# Examples"));
        assert!(!desc
            .description
            .contains("let result = example_function(10);"));
        assert!(!desc.description.contains("# Panics"));
        assert!(!desc
            .description
            .contains("This function might panic if input is negative."));
        assert!(!desc.description.contains("# Errors"));
        assert!(!desc.description.contains("# Safety"));

        assert_eq!(desc.arguments.len(), 1);
        let input_value_arg = desc.arguments.get("input_value").unwrap();
        assert_eq!(input_value_arg.description, "The value to process.");
        assert!(matches!(input_value_arg.arg_type, ArgumentType::I64));
        assert!(input_value_arg.required);
    }

    // --- New test for custom struct return ---
    #[test]
    fn test_macro_custom_struct_return() {
        let tool = GetCustomResultTool;
        let desc = tool.get_description();

        assert_eq!(desc.name, "get_custom_result");
        assert!(desc
            .description
            .contains("A tool that generates a custom result struct."));
        assert_eq!(desc.arguments.len(), 3);

        let input_id_arg = desc.arguments.get("input_id").unwrap();
        assert_eq!(input_id_arg.description, "An identifier for the result.");
        assert!(matches!(input_id_arg.arg_type, ArgumentType::U32));
        assert!(input_id_arg.required);

        let input_message_arg = desc.arguments.get("input_message").unwrap();
        assert_eq!(
            input_message_arg.description,
            "A message to include in the result."
        );
        assert!(matches!(input_message_arg.arg_type, ArgumentType::Text));
        assert!(input_message_arg.required);

        let success_status_arg = desc.arguments.get("success_status").unwrap();
        assert_eq!(
            success_status_arg.description,
            "Whether the operation was successful."
        );
        assert!(matches!(success_status_arg.arg_type, ArgumentType::Boolean));
        assert!(success_status_arg.required);

        let json_args_string = "{\
        \"input_id\": 123,\
        \"input_message\": \"Hello Custom!\", \
        \"success_status\": true }"
            .to_string(); // Convert to String
        let result = tool.call(json_args_string).unwrap();
        assert_eq!(
            result,
            MyCustomResult {
                id: 123,
                message: "Processed: Hello Custom!".to_string(),
                is_success: true,
            }
        );
    }

    // --- Tests for optional arguments ---
    #[test]
    fn test_macro_call_optional_args_all_present() {
        let tool = GreetPersonOptionalTool;
        let json_args_string = "{\
            \"name\": \"Alice\",\
            \"greeting\": \"Hi\",\
            \"age\": 30\
        }"
        .to_string();
        let result = tool.call(json_args_string).unwrap();
        assert_eq!(result, "Hi Alice, you are 30 years old!");
    }

    #[test]
    fn test_macro_call_optional_args_greeting_missing() {
        let tool = GreetPersonOptionalTool;
        let json_args_string = "{\
            \"name\": \"Bob\",\
            \"age\": 25\
        }"
        .to_string();
        let result = tool.call(json_args_string).unwrap();
        assert_eq!(result, "Hello Bob, you are 25 years old!");
    }

    #[test]
    fn test_macro_call_optional_args_age_missing() {
        let tool = GreetPersonOptionalTool;
        let json_args_string = "{\
            \"name\": \"Charlie\",\
            \"greeting\": \"Greetings\"\
        }"
        .to_string();
        let result = tool.call(json_args_string).unwrap();
        assert_eq!(result, "Greetings Charlie!");
    }

    #[test]
    fn test_macro_call_optional_args_all_missing() {
        let tool = GreetPersonOptionalTool;
        let json_args_string = "{\
            \"name\": \"David\"\
        }"
        .to_string();
        let result = tool.call(json_args_string).unwrap();
        assert_eq!(result, "Hello David!");
    }

    #[test]
    fn test_macro_call_optional_args_greeting_null() {
        let tool = GreetPersonOptionalTool;
        let json_args_string = "{\
            \"name\": \"Eve\",\
            \"greeting\": null,\
            \"age\": 40\
        }"
        .to_string();
        let result = tool.call(json_args_string).unwrap();
        assert_eq!(result, "Hello Eve, you are 40 years old!");
    }

    #[test]
    fn test_macro_call_optional_args_age_null() {
        let tool = GreetPersonOptionalTool;
        let json_args_string = "{\
            \"name\": \"Frank\",\
            \"greeting\": \"Yo\",\
            \"age\": null\
        }"
        .to_string();
        let result = tool.call(json_args_string).unwrap();
        assert_eq!(result, "Yo Frank!");
    }

    // --- Tests for Vec<T> arguments ---
    #[test]
    fn test_macro_description_vec_i32() {
        let tool = ProcessNumbersTool;
        let desc = tool.get_description();

        assert_eq!(desc.name, "process_numbers");
        assert!(desc
            .description
            .contains("A tool that processes a list of integers."));
        assert_eq!(desc.arguments.len(), 1);

        let numbers_arg = desc.arguments.get("numbers").unwrap();
        assert_eq!(numbers_arg.name, "numbers");
        assert_eq!(numbers_arg.description, "A list of integer values.");
        assert!(
            matches!(numbers_arg.arg_type, ArgumentType::Vec(ref box_type) if **box_type == ArgumentType::I32)
        );
        assert!(numbers_arg.required);
    }

    #[test]
    fn test_macro_call_vec_i32() {
        let tool = ProcessNumbersTool;
        let json_args_string = "{\"numbers\": [1, 2, 3, 4, 5]}".to_string();
        let result = tool.call(json_args_string).unwrap();
        assert_eq!(result, 15);
    }

    #[test]
    fn test_macro_description_vec_string() {
        let tool = ConcatenateStringsTool;
        let desc = tool.get_description();

        assert_eq!(desc.name, "concatenate_strings");
        assert!(desc
            .description
            .contains("A tool that concatenates a list of strings."));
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

    #[test]
    fn test_macro_call_vec_string() {
        let tool = ConcatenateStringsTool;
        let json_args_string =
            "{\"words\": [\"hello\", \"world\"], \"separator\": \"-\"}".to_string();
        let result = tool.call(json_args_string).unwrap();
        assert_eq!(result, "hello-world");
    }

    #[test]
    fn test_macro_description_vec_bool() {
        let tool = CheckAnyTrueTool;
        let desc = tool.get_description();

        assert_eq!(desc.name, "check_any_true");
        assert!(desc
            .description
            .contains("A tool that checks if any boolean in a list is true."));
        assert_eq!(desc.arguments.len(), 1);

        let flags_arg = desc.arguments.get("flags").unwrap();
        assert_eq!(flags_arg.name, "flags");
        assert_eq!(flags_arg.description, "A list of boolean flags.");
        assert!(
            matches!(flags_arg.arg_type, ArgumentType::Vec(ref box_type) if **box_type == ArgumentType::Boolean)
        );
        assert!(flags_arg.required);
    }

    #[test]
    fn test_macro_call_vec_bool() {
        let tool = CheckAnyTrueTool;
        let json_args_string = "{\"flags\": [true, false, true]}".to_string();
        let result = tool.call(json_args_string).unwrap();
        assert!(result);

        let json_args_string_false = "{\"flags\": [false, false]}".to_string();
        let result_false = tool.call(json_args_string_false).unwrap();
        assert!(!result_false);
    }

    #[test]
    fn test_macro_description_vec_f64() {
        let tool = CalculateAverageTool;
        let desc = tool.get_description();

        assert_eq!(desc.name, "calculate_average");
        assert!(desc
            .description
            .contains("A tool that calculates the average of a list of floating-point numbers."));
        assert_eq!(desc.arguments.len(), 1);

        let values_arg = desc.arguments.get("values").unwrap();
        assert_eq!(values_arg.name, "values");
        assert_eq!(values_arg.description, "A list of floating-point values.");
        assert!(
            matches!(values_arg.arg_type, ArgumentType::Vec(ref box_type) if **box_type == ArgumentType::Float)
        );
        assert!(values_arg.required);
    }

    #[test]
    fn test_macro_call_vec_f64() {
        let tool = CalculateAverageTool;
        let json_args_string = "{\"values\": [10.0, 20.0, 30.0]}".to_string();
        let result = tool.call(json_args_string).unwrap();
        assert_eq!(result, 20.0);

        let json_args_string_empty = "{\"values\": []}".to_string();
        let result_empty = tool.call(json_args_string_empty).unwrap();
        assert_eq!(result_empty, 0.0);
    }
}
