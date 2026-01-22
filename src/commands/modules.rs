use anyhow::Result;

use crate::client::CanvasClient;
use crate::models::{Module, ModuleItem};

pub async fn list_modules(client: &CanvasClient, course_id: u64, pretty: bool) -> Result<()> {
    let modules: Vec<Module> = client
        .get(&format!("/courses/{}/modules", course_id))
        .await?;

    if pretty {
        println!("Modules in Course {}:", course_id);
        println!("{:-<60}", "");
        for module in &modules {
            let state = module.state.as_deref().unwrap_or("unknown");
            let items = module.items_count.unwrap_or(0);
            println!("[{}] {} ({} items, {})", module.id, module.name, items, state);
        }
    } else {
        println!("{}", serde_json::to_string(&modules)?);
    }

    Ok(())
}

pub async fn get_module(
    client: &CanvasClient,
    course_id: u64,
    module_id: u64,
    pretty: bool,
) -> Result<()> {
    let module: Module = client
        .get_with_params(
            &format!("/courses/{}/modules/{}", course_id, module_id),
            &[("include[]", "items")],
        )
        .await?;

    if pretty {
        println!("Module: {}", module.name);
        println!("ID: {}", module.id);
        if let Some(state) = &module.state {
            println!("State: {}", state);
        }
        if let Some(items) = &module.items {
            println!("\nItems:");
            for item in items {
                print_module_item(item, "  ");
            }
        }
    } else {
        println!("{}", serde_json::to_string(&module)?);
    }

    Ok(())
}

pub async fn list_module_items(
    client: &CanvasClient,
    course_id: u64,
    module_id: u64,
    pretty: bool,
) -> Result<()> {
    let items: Vec<ModuleItem> = client
        .get(&format!(
            "/courses/{}/modules/{}/items",
            course_id, module_id
        ))
        .await?;

    if pretty {
        println!("Items in Module {}:", module_id);
        println!("{:-<60}", "");
        for item in &items {
            print_module_item(item, "");
        }
    } else {
        println!("{}", serde_json::to_string(&items)?);
    }

    Ok(())
}

fn print_module_item(item: &ModuleItem, indent: &str) {
    let completed = item
        .completion_requirement
        .as_ref()
        .and_then(|r| r.completed)
        .map(|c| if c { "[x]" } else { "[ ]" })
        .unwrap_or("   ");
    println!(
        "{}{} [{}] {} ({})",
        indent, completed, item.id, item.title, item.item_type
    );
}
