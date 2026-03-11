use anyhow::Result;
use ollama_rs::generation::completion::request::GenerationRequest;
use ollama_rs::Ollama;

pub struct AiClient {
    ollama: Ollama,
    model: String,
}

impl AiClient {
    pub fn new(model: String) -> Self {
        Self {
            ollama: Ollama::default(),
            model,
        }
    }

    pub async fn generate_commit_message(&self, diff: &str) -> Result<String> {
        let prompt = format!(
            "You are a helpful assistant that generates git commit messages based on professional standards like Conventional Commits.\n\
            Given the following diff of staged changes, generate 3 concise and descriptive commit messages.\n\
            Each message should be on a new line. Do not include any other text, explanations, or formatting like bullet points.\n\n\
            Diff:\n\
            {}\n\n\
            Output format:\n\
            feat: description\n\
            fix: description\n\
            docs: description",
            diff
        );

        let res = self.ollama
            .generate(GenerationRequest::new(self.model.clone(), prompt))
            .await?;

        Ok(res.response)
    }
}
