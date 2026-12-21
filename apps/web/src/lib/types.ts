export interface User {
  id: number;
  display_name: string;
  email: string;
  created_at: string;
}

export type ConnectionStatus = 'healthy' | 'error' | 'unchecked';

export interface Connection {
  id: number;
  name: string;
  host: string;
  database_name: string;
  ssl_mode: string;
  status: ConnectionStatus;
  checked_at: string | null;
  created_at: string;
  updated_at: string;
}

export interface AuditEvent {
  id: number;
  action: string;
  actor: string | null;
  detail: string;
  connection_id: number | null;
  created_at: string;
}

export interface DashboardSummary {
  connections: number;
  healthy: number;
  attention: number;
  unchecked: number;
  recent_connections: Connection[];
  recent_activity: AuditEvent[];
}

export interface SchemaInfo { name: string; tables: number }

export type TableKind = 'table' | 'partitioned' | 'view' | 'materialized' | 'foreign';

export interface TableInfo {
  name: string;
  kind: TableKind;
  estimated_rows: number;
  total_bytes: number;
  description: string | null;
}

export interface ColumnInfo {
  name: string;
  data_type: string;
  nullable: boolean;
  default_expr: string | null;
  is_primary: boolean;
}

export interface IndexInfo {
  name: string;
  is_unique: boolean;
  is_primary: boolean;
  definition: string;
}

export interface ForeignKeyInfo {
  name: string;
  referenced_schema: string;
  referenced_table: string;
  definition: string;
}

export interface TableDetail {
  schema: string;
  table: string;
  columns: ColumnInfo[];
  indexes: IndexInfo[];
  foreign_keys: ForeignKeyInfo[];
}

export type View = 'overview' | 'connections' | 'explorer' | 'activity';
