use std::io::{self, Write};
use std::collections::HashMap;

#[derive(Debug, Clone)]
struct Bill {
    id: u32,
    name: String,
    amount: f64,
}

struct BillManager {
    bills: HashMap<u32, Bill>,
    next_id: u32,
}

impl BillManager {
    fn new() -> Self {
        BillManager {
            bills: HashMap::new(),
            next_id: 1,
        }
    }

    fn add_bill(&mut self, name: String, amount: f64) {
        let id = self.next_id;
        self.bills.insert(id, Bill { id, name, amount });
        self.next_id += 1;
        println!("Bill added successfully with ID: {}", id);
    }

    fn view_bills(&self) {
        if self.bills.is_empty() {
            println!("No bills found. Add some bills first!");
            return;
        }

        println!("\nYour Bills:");
        println!("{:-<50}", "");
        println!("{:^5} | {:^25} | {:^10}", "ID", "Name", "Amount");
        println!("{:-<50}", "");
        
        for bill in self.bills.values() {
            println!("{:^5} | {:25} | ${:>9.2}", bill.id, bill.name, bill.amount);
        }
        println!("{:-<50}", "");
    }
    
    fn remove_bill(&mut self, id: u32) -> bool {
        if self.bills.remove(&id).is_some() {
            println!("Bill with ID {} removed successfully!", id);
            true
        } else {
            println!("Bill with ID {} not found!", id);
            false
        }
    }
    
    fn edit_bill(&mut self, id: u32, name: Option<String>, amount: Option<f64>) -> bool {
        if let Some(bill) = self.bills.get_mut(&id) {
            if let Some(new_name) = name {
                bill.name = new_name;
            }
            if let Some(new_amount) = amount {
                bill.amount = new_amount;
            }
            println!("Bill with ID {} edited successfully!", id);
            true
        } else {
            println!("Bill with ID {} not found!", id);
            false
        }
    }
    
    fn get_bill(&self, id: u32) -> Option<&Bill> {
        self.bills.get(&id)
    }
}

fn get_input(prompt: &str) -> String {
    print!("{}", prompt);
    io::stdout().flush().unwrap();
    
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    input.trim().to_string()
}

fn get_amount(prompt: &str) -> Option<f64> {
    let input = get_input(prompt);
    match input.parse::<f64>() {
        Ok(amount) if amount >= 0.0 => Some(amount),
        _ => {
            println!("Invalid amount. Please enter a positive number.");
            None
        }
    }
}

fn get_id(prompt: &str) -> Option<u32> {
    let input = get_input(prompt);
    match input.parse::<u32>() {
        Ok(id) => Some(id),
        _ => {
            println!("Invalid ID. Please enter a number.");
            None
        }
    }
}

fn add_bill_menu(manager: &mut BillManager) {
    println!("\nAdd New Bill");
    println!("{:-<30}", "");
    
    let name = get_input("Enter bill name: ");
    if name.is_empty() {
        println!("Bill name cannot be empty!");
        return;
    }
    
    let amount = match get_amount("Enter amount owed: $") {
        Some(amt) => amt,
        None => return,
    };
    
    manager.add_bill(name, amount);
}

fn remove_bill_menu(manager: &mut BillManager) {
    println!("\nRemove Bill");
    println!("{:-<30}", "");
    
    if manager.bills.is_empty() {
        println!("No bills to remove!");
        return;
    }
    
    manager.view_bills();
    
    let id = match get_id("Enter bill ID to remove: ") {
        Some(id) => id,
        None => return,
    };
    
    manager.remove_bill(id);
}

fn edit_bill_menu(manager: &mut BillManager) {
    println!("\nEdit Bill");
    println!("{:-<30}", "");
    
    if manager.bills.is_empty() {
        println!("No bills to edit!");
        return;
    }
    
    manager.view_bills();
    
    let id = match get_id("Enter bill ID to edit: ") {
        Some(id) => id,
        None => return,
    };
    
    let bill = match manager.get_bill(id) {
        Some(b) => b,
        None => return,
    };
    
    println!("\nCurrent bill details:");
    println!("  Name: {}", bill.name);
    println!("  Amount: ${:.2}", bill.amount);
    println!("\nPress Enter to keep current value.");
    
    loop {
        let new_name = get_input("New name: ");
        let new_amount = get_amount("New amount: $");
        
        println!("\nReview Changes:");
        if !new_name.is_empty() {
            println!("  Name: '{}' → '{}'", bill.name, new_name);
        }
        if let Some(amt) = new_amount {
            println!("  Amount: ${:.2} → ${:.2}", bill.amount, amt);
        }
        
        let confirm = get_input("\nSave these changes? (y/n): ").to_lowercase();
        
        match confirm.as_str() {
            "y" | "yes" => {
                let name_to_save = if new_name.is_empty() { None } else { Some(new_name) };
                manager.edit_bill(id, name_to_save, new_amount);
                break;
            }
            "n" | "no" => {
                println!("Changes cancelled. Bill remains unchanged.");
                break;
            }
            _ => println!("Please answer 'y' or 'n'"),
        }
    }
}

fn main() {
    let mut manager = BillManager::new();
    
    loop {
        println!("\nBILL MANAGER");
        println!("{:=<30}", "");
        println!("1. Add Bill");
        println!("2. View Bills");
        println!("3. Remove Bill");
        println!("4. Edit Bill");
        println!("5. Exit");
        println!("{:=<30}", "");
        
        let choice = get_input("Choose an option (1-5): ");
        
        match choice.as_str() {
            "1" => add_bill_menu(&mut manager),
            "2" => manager.view_bills(),
            "3" => remove_bill_menu(&mut manager),
            "4" => edit_bill_menu(&mut manager),
            "5" => {
                println!("Goodbye!");
                break;
            }
            _ => println!("Invalid option. Please choose 1, 2, 3, 4, or 5."),
        }
    }
}