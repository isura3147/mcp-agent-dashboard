<script>
  import { invoke } from "@tauri-apps/api/core";

  let userInput = "";
  let agentResponse = "System Idle. Awaiting prompt...";
  let pipelineStatus = "Disconnected";

  async function sendToAgent() {
    agentResponse = "Agent is thinking...";
    try {
      // Call our Rust native backend handler
      agentResponse = await invoke("process_through_agent", { message: userInput });
      pipelineStatus = "Connected & Active";
    } catch (err) {
      agentResponse = `Error executing pipeline: ${err}`;
      pipelineStatus = "Pipeline Error";
    }
  }
</script>

<main class="container">
  <h2>Agentic MCP Dashboard</h2>
  
  <div class="card">
    <p><strong>System Pipeline Status:</strong> {pipelineStatus}</p>
  </div>

  <div class="row">
    <input 
      bind:value={userInput} 
      placeholder="Ask the Agent to check the database or bucket..." 
    />
    <button on:click={sendToAgent}>Run Sprint Test</button>
  </div>

  <div class="output-box">
    <h3>Agent Engine Output:</h3>
    <pre>{agentResponse}</pre>
  </div>
</main>

<style>
  .container { padding: 2rem; font-family: sans-serif; max-width: 600px; margin: 0 auto; }
  .card { background: #f4f4f4; padding: 1rem; border-radius: 6px; margin-bottom: 1rem; }
  .row { display: flex; gap: 10px; margin-bottom: 1rem; }
  input { flex: 1; padding: 0.5rem; border: 1px solid #ccc; border-radius: 4px; }
  button { padding: 0.5rem 1rem; background: #007acc; color: white; border: none; border-radius: 4px; cursor: pointer; }
  .output-box { background: #1e1e1e; color: #39ff14; padding: 1rem; border-radius: 6px; min-height: 100px; }
  pre { margin: 0; white-space: pre-wrap; }
</style>
