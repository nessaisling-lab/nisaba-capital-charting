CREATE TABLE IF NOT EXISTS finviz_data (
    ticker VARCHAR(20) PRIMARY KEY,
    target_price NUMERIC,
    short_float NUMERIC,
    insider_own NUMERIC,
    rsi_14 NUMERIC,
    volatility_week NUMERIC,
    volatility_month NUMERIC,
    support NUMERIC,
    resistance NUMERIC,
    trend VARCHAR(50),
    pattern VARCHAR(100),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
