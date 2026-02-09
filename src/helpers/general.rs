use serde::de::DeserializeOwned;

use crate::models::generals::llm::Message;
use crate::helpers::command_line::PrintCommand;
use crate::apis::call_request::call_gpt;


// Extend ai functions to encourage specific output
pub fn extend_ai_functions(ai_func: fn(&str)-> &'static str, func_input: &str) -> Message{
    let ai_function_str = ai_func(func_input);

    // Extend the string to encourage only printing the output
    let msg: String = format!("FUNCTION: {} INSTRUCTION: you are a function printer. You ONLY print the results of functions. Nothing else. No Commentary. Here is the input to the function: {}", ai_function_str, func_input );

    // Return Message

    Message{
        role: "system".to_string(),
        content: msg
    }



}

// performs call to LLM GPT

pub async fn ai_task_request(msg_context: String, agent_position: &str, agent_operation:&str, function_pass: for<'a> fn(&'a str) -> &'static str) -> String{

    // Extend AI function
    let extended_msg: Message = extend_ai_functions(function_pass, &msg_context);

    // print current status
    PrintCommand::AICall.print_agent_message(agent_position, agent_operation);

    // Get LLM Response
    let llm_response_res: Result<String, Box<dyn std::error::Error + Send>> = call_gpt(vec![extended_msg.clone()]).await;

    // Return success or tryagain
   match llm_response_res{
        Ok(llm_resp)=> llm_resp,
        Err(_) => call_gpt(vec![extended_msg.clone()])
        .await
        .expect("Failed twice to call OpenAI")
    }

   
}

// Performs call to llm GPT - Decoded

pub async fn ai_task_request_decoded<T: DeserializeOwned>(msg_context: String, agent_position: &str, agent_operation:&str, function_pass: for<'a> fn(&'a str) -> &'static str) -> T{

    let llm_response: String = ai_task_request(msg_context, agent_position, agent_operation, function_pass).await;

    let decoded_response: T = serde_json::from_str(llm_response.as_str())
        .expect("Failed to decode ai responsefrom serde_json");
    
    decoded_response
   
}

#[cfg(test)]
mod tests{
    use super::*;
    use crate::ai_functions::aifunc_managing::convert_user_input_to_goal;

    #[test]
    fn tests_extending_ai_functions(){
        let extended_msg: Message = extend_ai_functions(convert_user_input_to_goal, "dummy varriable");

        assert_eq!(extended_msg.role, "system".to_string());
    }

    #[tokio::test]
    async fn tests_ai_task_request(){
        let ai_func_param: String = "Build me a webserver for making stock api requests".to_string();

        let res = ai_task_request(
            ai_func_param,
             "Managing Agent", 
             "Defining user requirements",
             convert_user_input_to_goal
            ).await;
        assert!(res.len() > 20);
        dbg!(res);
    }
}