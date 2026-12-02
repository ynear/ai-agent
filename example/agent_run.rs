use ai_agent::{agent::Agent, constant::FREE_MODEL, tools::build_toolbox};
use chrono::Local;
use tracing::Level;
use tracing_subscriber::FmtSubscriber;

/// 跟 simple_agent_loop.rs 是同一个测试场景，
/// 区别是这里用新的 Agent::run 代替了裸的 chat_complete，
/// 好处是这次执行的完整轨迹（ExecutionContext）现在可以拿到手，
/// 而且有了步数上限，不会无限循环下去。
#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv()?;

    let subscriber = FmtSubscriber::builder()
        .with_max_level(Level::INFO)
        .finish();
    tracing::subscriber::set_global_default(subscriber)?;

    let toolbox = build_toolbox();

    let now = Local::now();
    let current_time = now.format("%Y-%m-%d %H:%M:%S").to_string();

    let instructions = format!(
        r#"你是一位专业、可靠、乐于帮助用户的 AI 助手。

当前本地时间：{}

请始终将"今天"、"昨天"、"明天"、"本周"、"本月"、"上个月"等相对时间，
解释为相对于上面的当前时间。

工具使用原则：
1. 如果问题可以直接回答，则直接回答，不要调用工具。
2. 需要精确计算时，使用 Calculator 工具。
3. 不要猜测工具可以提供的数据，工具能给出答案就调用工具，不要回答"我不知道"。
4. 工具返回结果以后，直接根据结果生成自然、简洁、准确的回答，不要把工具调用过程告诉用户。"#,
        current_time
    );

    let agent = Agent::new(FREE_MODEL, Some(&instructions), &toolbox).with_max_steps(8);

    println!("\n=== Agent::run 测试 ===");
    let result = agent.run(r"12345 * 6789等于多少").await?;

    println!("回答: {}", result.output);
    println!(
        "\n本次执行一共走了 {} 步，记录了 {} 条 Event（execution_id = {}）",
        result.context.current_step,
        result.context.events.len(),
        result.context.execution_id
    );

    println!("{:#?}", result.context);

    Ok(())
}
