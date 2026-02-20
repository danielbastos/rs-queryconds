#[derive(Debug)]
pub enum OrderDirection {
    Asc,
    Desc,
}

impl Default for OrderDirection {
    fn default() -> Self {
        Self::Asc
    }
}

#[derive(Debug)]
pub struct SearchOptions {
    pub limit: Option<i64>,
    pub offset: Option<i64>,
    pub order_by: Option<String>,
    pub order_direction: OrderDirection,
}

impl Default for SearchOptions {
    fn default() -> Self {
        Self {
            limit: None,
            offset: None,
            order_by: None,
            order_direction: OrderDirection::default(),
        }
    }
}

#[derive(Debug, PartialEq)]
pub enum LogicalOperator {
    And,
    Or,
}

#[derive(Debug, PartialEq)]
pub enum Operator {
    Eq,
    Neq,
    Gt,
    Gte,
    Lt,
    Lte,
    Like,
    In,
    NotIn,
}

#[derive(Debug)]
pub struct FilterValue {
    pub logical_operator: LogicalOperator,
    pub operator: Operator,
    pub field: String,
    pub value: String,
    pub next: Vec<FilterValue>,
}

impl Default for FilterValue {
    fn default() -> Self {
        Self {
            logical_operator: LogicalOperator::And,
            operator: Operator::Eq,
            field: String::new(),
            value: String::new(),
            next: Vec::new(),
        }
    }
}

#[derive(Debug)]
pub struct Query {
    pub options: SearchOptions,
    pub conds: Box<Vec<FilterValue>>,
}

impl Default for Query {
    fn default() -> Self {
        Self {
            options: SearchOptions::default(),
            conds: Box::new(Vec::new()),
        }
    }
}

impl Query {
    fn get_operator_sql(operator: &Operator) -> &'static str {
        match operator {
            Operator::Eq => "=",
            Operator::Neq => "!=",
            Operator::Gt => ">",
            Operator::Gte => ">=",
            Operator::Lt => "<",
            Operator::Lte => "<=",
            Operator::Like => "LIKE",
            Operator::In => "IN",
            Operator::NotIn => "NOT IN",
        }
    }

    fn get_logical_operator_sql(logical_operator: &LogicalOperator) -> &'static str {
        match logical_operator {
            LogicalOperator::And => "AND",
            LogicalOperator::Or => "OR",
        }
    }

    fn get_order_direction_sql(order_direction: &OrderDirection) -> &'static str {
        match order_direction {
            OrderDirection::Asc => "ASC",
            OrderDirection::Desc => "DESC",
        }
    }

    fn get_next_conditions_sql(conds: &[FilterValue]) -> String {
        let mut sql = String::new();

        for (i, cond) in conds.iter().enumerate() {
            if i > 0 {
                sql.push_str(&format!(" {} ", Self::get_logical_operator_sql(&cond.logical_operator)));
            }
            sql.push_str(&format!("{} {} '{}'", cond.field, Self::get_operator_sql(&cond.operator), cond.value));
            if !cond.next.is_empty() {
                let first_logical_operator = &cond.next.first().unwrap().logical_operator;
                sql.push_str(&format!(" {} (", Self::get_logical_operator_sql(&first_logical_operator)));

                sql.push_str(&Self::get_next_conditions_sql(&cond.next));
                sql.push_str(")");
            }
        }

        sql
    }

    fn get_where_clause(&self) -> String {
        let mut where_clause = String::new();

        if !self.conds.is_empty() {
            where_clause.push_str("WHERE ");
            where_clause.push_str(&Self::get_next_conditions_sql(&self.conds));
        }
        
        where_clause
    }

    pub fn sql(&self) -> String {
        let mut sql = String::new();

        sql.push_str(&self.get_where_clause());

        if let Some(order_by) = &self.options.order_by {
            sql.push_str(&format!(" ORDER BY {} {}", order_by, Self::get_order_direction_sql(&self.options.order_direction)));
        }

        if let Some(limit) = self.options.limit {
            sql.push_str(&format!(" LIMIT {}", limit));
        }

        if let Some(offset) = self.options.offset {
            sql.push_str(&format!(" OFFSET {}", offset));
        }

        sql
    }
}

#[cfg(test)]
mod tests {
    use super::{FilterValue, LogicalOperator, Operator, OrderDirection, Query, SearchOptions};

    #[test]
    fn should_build_query_struct() {
        let query = Query {
            conds: Box::new(vec![
                FilterValue {
                    operator: Operator::Eq,
                    field: "status".to_string(),
                    value: "active".to_string(),
                    ..FilterValue::default()
                },
                FilterValue {
                    operator: Operator::Eq,
                    field: "role".to_string(),
                    value: "admin".to_string(),
                    next: vec![
                        FilterValue {
                            logical_operator: LogicalOperator::Or,
                            operator: Operator::Eq,
                            field: "department".to_string(),
                            value: "IT".to_string(),
                            ..FilterValue::default()
                        },
                        FilterValue {
                            operator: Operator::Eq,
                            field: "department".to_string(),
                            value: "FIN".to_string(),
                            ..FilterValue::default()
                        }
                    ],
                    ..FilterValue::default()
                },
            ]),
            options: SearchOptions {
                limit: Some(10),
                offset: Some(0),
                order_by: Some("name".to_string()),
                order_direction: OrderDirection::Asc,
                ..SearchOptions::default()
            },
            ..Query::default()
        };


        assert_eq!(query.options.limit, Some(10));
        assert_eq!(query.options.offset, Some(0));
        assert_eq!(query.options.order_by, Some("name".to_string()));
        assert_eq!(query.conds.len(), 2);

        let first_cond = &query.conds[0];
        assert_eq!(first_cond.logical_operator, LogicalOperator::And);
        assert_eq!(first_cond.operator, Operator::Eq);
        assert_eq!(first_cond.field, "status".to_string());
        assert_eq!(first_cond.value, "active".to_string());

        let second_cond = &query.conds[1];
        assert_eq!(second_cond.logical_operator, LogicalOperator::And);
        assert_eq!(second_cond.operator, Operator::Eq);
        assert_eq!(second_cond.field, "role".to_string());
        assert_eq!(second_cond.value, "admin".to_string());
        assert_eq!(second_cond.next.len(), 2);

        let nested_cond = &second_cond.next[0];
        assert_eq!(nested_cond.logical_operator, LogicalOperator::Or);
        assert_eq!(nested_cond.operator, Operator::Eq);
        assert_eq!(nested_cond.field, "department".to_string());
        assert_eq!(nested_cond.value, "IT".to_string());

        let nested_cond = &second_cond.next[1];
        assert_eq!(nested_cond.logical_operator, LogicalOperator::And);
        assert_eq!(nested_cond.operator, Operator::Eq);
        assert_eq!(nested_cond.field, "department".to_string());
        assert_eq!(nested_cond.value, "FIN".to_string());   

        let sql = query.sql();

        println!("{:#?}", query);
        println!("Generated SQL: {}", sql);

       assert_eq!(sql, "WHERE status = 'active' AND role = 'admin' OR (department = 'IT' AND department = 'FIN') ORDER BY name ASC LIMIT 10 OFFSET 0");
    }
}
