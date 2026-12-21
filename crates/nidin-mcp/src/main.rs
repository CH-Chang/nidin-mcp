mod server;

use rmcp::ServiceExt;

use crate::server::NidinMcpServer;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let server = NidinMcpServer::new()?;
    let service = server.serve(rmcp::transport::stdio()).await?;
    service.waiting().await?;
    Ok(())
}
