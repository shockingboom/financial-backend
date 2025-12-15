use rusqlite::{Connection, Result, params};
use std::sync::{Arc, Mutex};
use chrono::Utc;
use uuid::Uuid;

use crate::models::{
    Wallet, Category, Transaction, Budget, TransactionType,
    CreateWallet, CreateCategory, CreateTransaction, CreateBudget,
    UpdateWallet, UpdateCategory, UpdateTransaction, UpdateBudget,
    TransactionFilter, FinancialSummary, CategorySummary, MonthlyTrend,
};

pub type DbPool = Arc<Mutex<Connection>>;

pub fn init_db(path: &str) -> Result<DbPool> {
    let conn = Connection::open(path)?;
    
    // Create tables
    conn.execute_batch(
        "
        -- Wallets table
        CREATE TABLE IF NOT EXISTS wallets (
            id TEXT PRIMARY KEY,
            name TEXT NOT NULL,
            balance REAL DEFAULT 0,
            currency TEXT DEFAULT 'IDR',
            icon TEXT,
            color TEXT,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        );

        -- Categories table
        CREATE TABLE IF NOT EXISTS categories (
            id TEXT PRIMARY KEY,
            name TEXT NOT NULL,
            icon TEXT NOT NULL,
            color TEXT NOT NULL,
            category_type TEXT NOT NULL,
            is_default INTEGER DEFAULT 0,
            created_at TEXT NOT NULL
        );

        -- Transactions table
        CREATE TABLE IF NOT EXISTS transactions (
            id TEXT PRIMARY KEY,
            wallet_id TEXT NOT NULL,
            category_id TEXT NOT NULL,
            amount REAL NOT NULL,
            transaction_type TEXT NOT NULL,
            description TEXT,
            transaction_date TEXT NOT NULL,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL,
            FOREIGN KEY (wallet_id) REFERENCES wallets(id),
            FOREIGN KEY (category_id) REFERENCES categories(id)
        );

        -- Budgets table
        CREATE TABLE IF NOT EXISTS budgets (
            id TEXT PRIMARY KEY,
            category_id TEXT NOT NULL,
            limit_amount REAL NOT NULL,
            month INTEGER NOT NULL,
            year INTEGER NOT NULL,
            created_at TEXT NOT NULL,
            FOREIGN KEY (category_id) REFERENCES categories(id),
            UNIQUE(category_id, month, year)
        );

        -- Create indexes
        CREATE INDEX IF NOT EXISTS idx_transactions_wallet ON transactions(wallet_id);
        CREATE INDEX IF NOT EXISTS idx_transactions_category ON transactions(category_id);
        CREATE INDEX IF NOT EXISTS idx_transactions_date ON transactions(transaction_date);
        CREATE INDEX IF NOT EXISTS idx_budgets_period ON budgets(month, year);
        "
    )?;

    // Insert default categories if not exist
    let count: i32 = conn.query_row(
        "SELECT COUNT(*) FROM categories WHERE is_default = 1",
        [],
        |row| row.get(0)
    )?;

    if count == 0 {
        let now = Utc::now().to_rfc3339();
        let default_categories = vec![
            // Income categories
            ("Gaji", "💰", "#4CAF50", "income"),
            ("Bonus", "🎁", "#8BC34A", "income"),
            ("Investasi", "📈", "#00BCD4", "income"),
            ("Lainnya", "💵", "#9E9E9E", "income"),
            // Expense categories
            ("Makanan", "🍔", "#FF5722", "expense"),
            ("Transportasi", "🚗", "#2196F3", "expense"),
            ("Belanja", "🛒", "#E91E63", "expense"),
            ("Hiburan", "🎮", "#9C27B0", "expense"),
            ("Tagihan", "📄", "#FF9800", "expense"),
            ("Kesehatan", "🏥", "#F44336", "expense"),
            ("Pendidikan", "📚", "#3F51B5", "expense"),
            ("Lainnya", "📦", "#607D8B", "expense"),
        ];

        for (name, icon, color, cat_type) in default_categories {
            conn.execute(
                "INSERT INTO categories (id, name, icon, color, category_type, is_default, created_at) 
                 VALUES (?1, ?2, ?3, ?4, ?5, 1, ?6)",
                params![Uuid::new_v4().to_string(), name, icon, color, cat_type, &now]
            )?;
        }
    }

    // Insert default wallet if not exist
    let wallet_count: i32 = conn.query_row(
        "SELECT COUNT(*) FROM wallets",
        [],
        |row| row.get(0)
    )?;

    if wallet_count == 0 {
        let now = Utc::now().to_rfc3339();
        conn.execute(
            "INSERT INTO wallets (id, name, balance, currency, icon, color, created_at, updated_at)
             VALUES (?1, 'Dompet Utama', 0, 'IDR', '💳', '#6C5CE7', ?2, ?2)",
            params![Uuid::new_v4().to_string(), &now]
        )?;
    }

    Ok(Arc::new(Mutex::new(conn)))
}

// ==================== WALLET OPERATIONS ====================

pub fn get_all_wallets(pool: &DbPool) -> Result<Vec<Wallet>> {
    let conn = pool.lock().unwrap();
    let mut stmt = conn.prepare(
        "SELECT id, name, balance, currency, icon, color, created_at, updated_at FROM wallets ORDER BY created_at"
    )?;
    
    let wallets = stmt.query_map([], |row| {
        Ok(Wallet {
            id: row.get(0)?,
            name: row.get(1)?,
            balance: row.get(2)?,
            currency: row.get(3)?,
            icon: row.get(4)?,
            color: row.get(5)?,
            created_at: row.get::<_, String>(6)?.parse().unwrap_or_else(|_| Utc::now()),
            updated_at: row.get::<_, String>(7)?.parse().unwrap_or_else(|_| Utc::now()),
        })
    })?.collect::<Result<Vec<_>>>()?;
    
    Ok(wallets)
}

pub fn get_wallet_by_id(pool: &DbPool, id: &str) -> Result<Option<Wallet>> {
    let conn = pool.lock().unwrap();
    let mut stmt = conn.prepare(
        "SELECT id, name, balance, currency, icon, color, created_at, updated_at FROM wallets WHERE id = ?1"
    )?;
    
    let mut rows = stmt.query(params![id])?;
    if let Some(row) = rows.next()? {
        Ok(Some(Wallet {
            id: row.get(0)?,
            name: row.get(1)?,
            balance: row.get(2)?,
            currency: row.get(3)?,
            icon: row.get(4)?,
            color: row.get(5)?,
            created_at: row.get::<_, String>(6)?.parse().unwrap_or_else(|_| Utc::now()),
            updated_at: row.get::<_, String>(7)?.parse().unwrap_or_else(|_| Utc::now()),
        }))
    } else {
        Ok(None)
    }
}

pub fn create_wallet(pool: &DbPool, data: CreateWallet) -> Result<Wallet> {
    let conn = pool.lock().unwrap();
    let id = Uuid::new_v4().to_string();
    let now = Utc::now();
    let now_str = now.to_rfc3339();
    let currency = data.currency.unwrap_or_else(|| "IDR".to_string());
    
    conn.execute(
        "INSERT INTO wallets (id, name, balance, currency, icon, color, created_at, updated_at)
         VALUES (?1, ?2, 0, ?3, ?4, ?5, ?6, ?6)",
        params![&id, &data.name, &currency, &data.icon, &data.color, &now_str]
    )?;
    
    Ok(Wallet {
        id,
        name: data.name,
        balance: 0.0,
        currency,
        icon: data.icon,
        color: data.color,
        created_at: now,
        updated_at: now,
    })
}

pub fn update_wallet(pool: &DbPool, id: &str, data: UpdateWallet) -> Result<Option<Wallet>> {
    let conn = pool.lock().unwrap();
    let now_str = Utc::now().to_rfc3339();
    
    let mut updates = vec!["updated_at = ?1".to_string()];
    let mut param_idx = 2;
    
    if data.name.is_some() {
        updates.push(format!("name = ?{}", param_idx));
        param_idx += 1;
    }
    if data.icon.is_some() {
        updates.push(format!("icon = ?{}", param_idx));
        param_idx += 1;
    }
    if data.color.is_some() {
        updates.push(format!("color = ?{}", param_idx));
    }
    
    let sql = format!("UPDATE wallets SET {} WHERE id = ?{}", updates.join(", "), param_idx);
    
    // Build params dynamically
    let mut params_vec: Vec<Box<dyn rusqlite::ToSql>> = vec![Box::new(now_str)];
    if let Some(ref name) = data.name {
        params_vec.push(Box::new(name.clone()));
    }
    if let Some(ref icon) = data.icon {
        params_vec.push(Box::new(icon.clone()));
    }
    if let Some(ref color) = data.color {
        params_vec.push(Box::new(color.clone()));
    }
    params_vec.push(Box::new(id.to_string()));
    
    let params_refs: Vec<&dyn rusqlite::ToSql> = params_vec.iter().map(|p| p.as_ref()).collect();
    conn.execute(&sql, params_refs.as_slice())?;
    
    drop(conn);
    get_wallet_by_id(pool, id)
}

pub fn delete_wallet(pool: &DbPool, id: &str) -> Result<bool> {
    let conn = pool.lock().unwrap();
    let affected = conn.execute("DELETE FROM wallets WHERE id = ?1", params![id])?;
    Ok(affected > 0)
}

// ==================== CATEGORY OPERATIONS ====================

pub fn get_all_categories(pool: &DbPool) -> Result<Vec<Category>> {
    let conn = pool.lock().unwrap();
    let mut stmt = conn.prepare(
        "SELECT id, name, icon, color, category_type, is_default, created_at FROM categories ORDER BY is_default DESC, name"
    )?;
    
    let categories = stmt.query_map([], |row| {
        let cat_type_str: String = row.get(4)?;
        Ok(Category {
            id: row.get(0)?,
            name: row.get(1)?,
            icon: row.get(2)?,
            color: row.get(3)?,
            category_type: TransactionType::from_str(&cat_type_str).unwrap_or(TransactionType::Expense),
            is_default: row.get::<_, i32>(5)? == 1,
            created_at: row.get::<_, String>(6)?.parse().unwrap_or_else(|_| Utc::now()),
        })
    })?.collect::<Result<Vec<_>>>()?;
    
    Ok(categories)
}

pub fn create_category(pool: &DbPool, data: CreateCategory) -> Result<Category> {
    let conn = pool.lock().unwrap();
    let id = Uuid::new_v4().to_string();
    let now = Utc::now();
    let now_str = now.to_rfc3339();
    let icon = data.icon.unwrap_or_else(|| "📁".to_string());
    let color = data.color.unwrap_or_else(|| "#6C5CE7".to_string());
    
    conn.execute(
        "INSERT INTO categories (id, name, icon, color, category_type, is_default, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5, 0, ?6)",
        params![&id, &data.name, &icon, &color, data.category_type.as_str(), &now_str]
    )?;
    
    Ok(Category {
        id,
        name: data.name,
        icon,
        color,
        category_type: data.category_type,
        is_default: false,
        created_at: now,
    })
}

pub fn update_category(pool: &DbPool, id: &str, data: UpdateCategory) -> Result<bool> {
    let conn = pool.lock().unwrap();
    
    let mut updates = Vec::new();
    let mut params_vec: Vec<Box<dyn rusqlite::ToSql>> = Vec::new();
    
    if let Some(ref name) = data.name {
        updates.push(format!("name = ?{}", params_vec.len() + 1));
        params_vec.push(Box::new(name.clone()));
    }
    if let Some(ref icon) = data.icon {
        updates.push(format!("icon = ?{}", params_vec.len() + 1));
        params_vec.push(Box::new(icon.clone()));
    }
    if let Some(ref color) = data.color {
        updates.push(format!("color = ?{}", params_vec.len() + 1));
        params_vec.push(Box::new(color.clone()));
    }
    
    if updates.is_empty() {
        return Ok(false);
    }
    
    let sql = format!("UPDATE categories SET {} WHERE id = ?{} AND is_default = 0", 
                      updates.join(", "), params_vec.len() + 1);
    params_vec.push(Box::new(id.to_string()));
    
    let params_refs: Vec<&dyn rusqlite::ToSql> = params_vec.iter().map(|p| p.as_ref()).collect();
    let affected = conn.execute(&sql, params_refs.as_slice())?;
    Ok(affected > 0)
}

pub fn delete_category(pool: &DbPool, id: &str) -> Result<bool> {
    let conn = pool.lock().unwrap();
    // Only delete non-default categories
    let affected = conn.execute(
        "DELETE FROM categories WHERE id = ?1 AND is_default = 0", 
        params![id]
    )?;
    Ok(affected > 0)
}

// ==================== TRANSACTION OPERATIONS ====================

pub fn get_transactions(pool: &DbPool, filter: TransactionFilter) -> Result<Vec<Transaction>> {
    let conn = pool.lock().unwrap();
    
    let mut sql = String::from(
        "SELECT id, wallet_id, category_id, amount, transaction_type, description, 
                transaction_date, created_at, updated_at 
         FROM transactions WHERE 1=1"
    );
    let mut params_vec: Vec<Box<dyn rusqlite::ToSql>> = Vec::new();
    
    if let Some(ref wallet_id) = filter.wallet_id {
        sql.push_str(&format!(" AND wallet_id = ?{}", params_vec.len() + 1));
        params_vec.push(Box::new(wallet_id.clone()));
    }
    if let Some(ref category_id) = filter.category_id {
        sql.push_str(&format!(" AND category_id = ?{}", params_vec.len() + 1));
        params_vec.push(Box::new(category_id.clone()));
    }
    if let Some(ref tx_type) = filter.transaction_type {
        sql.push_str(&format!(" AND transaction_type = ?{}", params_vec.len() + 1));
        params_vec.push(Box::new(tx_type.clone()));
    }
    if let Some(ref start_date) = filter.start_date {
        sql.push_str(&format!(" AND transaction_date >= ?{}", params_vec.len() + 1));
        params_vec.push(Box::new(start_date.to_string()));
    }
    if let Some(ref end_date) = filter.end_date {
        sql.push_str(&format!(" AND transaction_date <= ?{}", params_vec.len() + 1));
        params_vec.push(Box::new(end_date.to_string()));
    }
    
    sql.push_str(" ORDER BY transaction_date DESC, created_at DESC");
    
    if let Some(limit) = filter.limit {
        sql.push_str(&format!(" LIMIT ?{}", params_vec.len() + 1));
        params_vec.push(Box::new(limit));
    }
    if let Some(offset) = filter.offset {
        sql.push_str(&format!(" OFFSET ?{}", params_vec.len() + 1));
        params_vec.push(Box::new(offset));
    }
    
    let params_refs: Vec<&dyn rusqlite::ToSql> = params_vec.iter().map(|p| p.as_ref()).collect();
    let mut stmt = conn.prepare(&sql)?;
    
    let transactions = stmt.query_map(params_refs.as_slice(), |row| {
        let tx_type_str: String = row.get(4)?;
        let date_str: String = row.get(6)?;
        Ok(Transaction {
            id: row.get(0)?,
            wallet_id: row.get(1)?,
            category_id: row.get(2)?,
            amount: row.get(3)?,
            transaction_type: TransactionType::from_str(&tx_type_str).unwrap_or(TransactionType::Expense),
            description: row.get(5)?,
            transaction_date: date_str.parse().unwrap_or_else(|_| chrono::Local::now().date_naive()),
            created_at: row.get::<_, String>(7)?.parse().unwrap_or_else(|_| Utc::now()),
            updated_at: row.get::<_, String>(8)?.parse().unwrap_or_else(|_| Utc::now()),
        })
    })?.collect::<Result<Vec<_>>>()?;
    
    Ok(transactions)
}

pub fn create_transaction(pool: &DbPool, data: CreateTransaction) -> Result<Transaction> {
    let conn = pool.lock().unwrap();
    let id = Uuid::new_v4().to_string();
    let now = Utc::now();
    let now_str = now.to_rfc3339();
    let tx_date = data.transaction_date.unwrap_or_else(|| chrono::Local::now().date_naive());
    
    conn.execute(
        "INSERT INTO transactions (id, wallet_id, category_id, amount, transaction_type, description, transaction_date, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?8)",
        params![
            &id, &data.wallet_id, &data.category_id, data.amount, 
            data.transaction_type.as_str(), &data.description, 
            tx_date.to_string(), &now_str
        ]
    )?;
    
    // Update wallet balance
    let balance_change = match data.transaction_type {
        TransactionType::Income => data.amount,
        TransactionType::Expense => -data.amount,
    };
    conn.execute(
        "UPDATE wallets SET balance = balance + ?1, updated_at = ?2 WHERE id = ?3",
        params![balance_change, &now_str, &data.wallet_id]
    )?;
    
    Ok(Transaction {
        id,
        wallet_id: data.wallet_id,
        category_id: data.category_id,
        amount: data.amount,
        transaction_type: data.transaction_type,
        description: data.description,
        transaction_date: tx_date,
        created_at: now,
        updated_at: now,
    })
}

pub fn delete_transaction(pool: &DbPool, id: &str) -> Result<bool> {
    let conn = pool.lock().unwrap();
    
    // Get transaction to revert balance
    let mut stmt = conn.prepare(
        "SELECT wallet_id, amount, transaction_type FROM transactions WHERE id = ?1"
    )?;
    let result: Option<(String, f64, String)> = stmt.query_row(params![id], |row| {
        Ok((row.get(0)?, row.get(1)?, row.get(2)?))
    }).ok();
    
    if let Some((wallet_id, amount, tx_type)) = result {
        // Revert balance
        let balance_change = if tx_type == "income" { -amount } else { amount };
        let now_str = Utc::now().to_rfc3339();
        conn.execute(
            "UPDATE wallets SET balance = balance + ?1, updated_at = ?2 WHERE id = ?3",
            params![balance_change, &now_str, &wallet_id]
        )?;
        
        // Delete transaction
        let affected = conn.execute("DELETE FROM transactions WHERE id = ?1", params![id])?;
        Ok(affected > 0)
    } else {
        Ok(false)
    }
}

// ==================== BUDGET OPERATIONS ====================

pub fn get_budgets(pool: &DbPool, month: i32, year: i32) -> Result<Vec<Budget>> {
    let conn = pool.lock().unwrap();
    let mut stmt = conn.prepare(
        "SELECT b.id, b.category_id, b.limit_amount, b.month, b.year, b.created_at,
                COALESCE(SUM(t.amount), 0) as spent
         FROM budgets b
         LEFT JOIN transactions t ON t.category_id = b.category_id 
             AND strftime('%m', t.transaction_date) = printf('%02d', b.month)
             AND strftime('%Y', t.transaction_date) = printf('%04d', b.year)
             AND t.transaction_type = 'expense'
         WHERE b.month = ?1 AND b.year = ?2
         GROUP BY b.id"
    )?;
    
    let budgets = stmt.query_map(params![month, year], |row| {
        Ok(Budget {
            id: row.get(0)?,
            category_id: row.get(1)?,
            limit_amount: row.get(2)?,
            month: row.get(3)?,
            year: row.get(4)?,
            created_at: row.get::<_, String>(5)?.parse().unwrap_or_else(|_| Utc::now()),
            spent_amount: row.get(6)?,
        })
    })?.collect::<Result<Vec<_>>>()?;
    
    Ok(budgets)
}

pub fn create_or_update_budget(pool: &DbPool, data: CreateBudget) -> Result<Budget> {
    let conn = pool.lock().unwrap();
    let now = Utc::now();
    let now_str = now.to_rfc3339();
    
    // Check if budget exists
    let existing: Option<String> = conn.query_row(
        "SELECT id FROM budgets WHERE category_id = ?1 AND month = ?2 AND year = ?3",
        params![&data.category_id, data.month, data.year],
        |row| row.get(0)
    ).ok();
    
    let id = if let Some(existing_id) = existing {
        // Update existing
        conn.execute(
            "UPDATE budgets SET limit_amount = ?1 WHERE id = ?2",
            params![data.limit_amount, &existing_id]
        )?;
        existing_id
    } else {
        // Create new
        let new_id = Uuid::new_v4().to_string();
        conn.execute(
            "INSERT INTO budgets (id, category_id, limit_amount, month, year, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![&new_id, &data.category_id, data.limit_amount, data.month, data.year, &now_str]
        )?;
        new_id
    };
    
    Ok(Budget {
        id,
        category_id: data.category_id,
        limit_amount: data.limit_amount,
        spent_amount: 0.0,
        month: data.month,
        year: data.year,
        created_at: now,
    })
}

pub fn delete_budget(pool: &DbPool, id: &str) -> Result<bool> {
    let conn = pool.lock().unwrap();
    let affected = conn.execute("DELETE FROM budgets WHERE id = ?1", params![id])?;
    Ok(affected > 0)
}

// ==================== ANALYTICS OPERATIONS ====================

pub fn get_financial_summary(pool: &DbPool) -> Result<FinancialSummary> {
    let conn = pool.lock().unwrap();
    
    let total_balance: f64 = conn.query_row(
        "SELECT COALESCE(SUM(balance), 0) FROM wallets",
        [],
        |row| row.get(0)
    )?;
    
    let wallets_count: i32 = conn.query_row(
        "SELECT COUNT(*) FROM wallets",
        [],
        |row| row.get(0)
    )?;
    
    let (total_income, total_expense, transactions_count): (f64, f64, i32) = conn.query_row(
        "SELECT 
            COALESCE(SUM(CASE WHEN transaction_type = 'income' THEN amount ELSE 0 END), 0),
            COALESCE(SUM(CASE WHEN transaction_type = 'expense' THEN amount ELSE 0 END), 0),
            COUNT(*)
         FROM transactions",
        [],
        |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?))
    )?;
    
    Ok(FinancialSummary {
        total_balance,
        total_income,
        total_expense,
        net_flow: total_income - total_expense,
        wallets_count,
        transactions_count,
    })
}

pub fn get_category_summary(pool: &DbPool, tx_type: &str, month: i32, year: i32) -> Result<Vec<CategorySummary>> {
    let conn = pool.lock().unwrap();
    
    let total: f64 = conn.query_row(
        "SELECT COALESCE(SUM(amount), 0) FROM transactions 
         WHERE transaction_type = ?1 
         AND strftime('%m', transaction_date) = printf('%02d', ?2)
         AND strftime('%Y', transaction_date) = printf('%04d', ?3)",
        params![tx_type, month, year],
        |row| row.get(0)
    )?;
    
    let mut stmt = conn.prepare(
        "SELECT c.id, c.name, c.icon, c.color, 
                COALESCE(SUM(t.amount), 0) as total_amount,
                COUNT(t.id) as tx_count
         FROM categories c
         LEFT JOIN transactions t ON t.category_id = c.id 
             AND t.transaction_type = ?1
             AND strftime('%m', t.transaction_date) = printf('%02d', ?2)
             AND strftime('%Y', t.transaction_date) = printf('%04d', ?3)
         WHERE c.category_type = ?1
         GROUP BY c.id
         HAVING total_amount > 0
         ORDER BY total_amount DESC"
    )?;
    
    let summaries = stmt.query_map(params![tx_type, month, year], |row| {
        let amount: f64 = row.get(4)?;
        Ok(CategorySummary {
            category_id: row.get(0)?,
            category_name: row.get(1)?,
            category_icon: row.get(2)?,
            category_color: row.get(3)?,
            total_amount: amount,
            transaction_count: row.get(5)?,
            percentage: if total > 0.0 { (amount / total) * 100.0 } else { 0.0 },
        })
    })?.collect::<Result<Vec<_>>>()?;
    
    Ok(summaries)
}

pub fn get_monthly_trends(pool: &DbPool, months: i32) -> Result<Vec<MonthlyTrend>> {
    let conn = pool.lock().unwrap();
    
    let mut stmt = conn.prepare(
        "SELECT 
            CAST(strftime('%m', transaction_date) AS INTEGER) as month,
            CAST(strftime('%Y', transaction_date) AS INTEGER) as year,
            COALESCE(SUM(CASE WHEN transaction_type = 'income' THEN amount ELSE 0 END), 0) as income,
            COALESCE(SUM(CASE WHEN transaction_type = 'expense' THEN amount ELSE 0 END), 0) as expense
         FROM transactions
         WHERE transaction_date >= date('now', ?1)
         GROUP BY year, month
         ORDER BY year, month"
    )?;
    
    let offset = format!("-{} months", months);
    let trends = stmt.query_map(params![offset], |row| {
        let income: f64 = row.get(2)?;
        let expense: f64 = row.get(3)?;
        Ok(MonthlyTrend {
            month: row.get(0)?,
            year: row.get(1)?,
            income,
            expense,
            net: income - expense,
        })
    })?.collect::<Result<Vec<_>>>()?;
    
    Ok(trends)
}
