from __future__ import annotations

import math

import pandas as pd
import pytest

from market_data import InvalidTicker, QuoteUnavailable, get_yfinance_quote


class FakeTicker:
    def __init__(self, info=None, history=None):
        self._info = info or {}
        self._history = history
        self.history_calls = 0

    @property
    def info(self):
        return self._info

    def history(self, **kwargs):
        self.history_calls += 1
        return self._history


def test_quote_uses_regular_market_price_and_computes_daily_change():
    ticker = FakeTicker(
        info={
            "regularMarketPrice": 105.25,
            "regularMarketPreviousClose": 100.0,
            "currency": "USD",
            "marketState": "REGULAR",
            "regularMarketTime": 1_700_000_000,
        }
    )

    quote = get_yfinance_quote(" aapl ", ticker_factory=lambda _: ticker)

    assert quote["ticker"] == "AAPL"
    assert quote["price"] == 105.25
    assert quote["previous_close"] == 100.0
    assert quote["change"] == 5.25
    assert quote["change_amount"] == 5.25
    assert quote["change_percent"] == 5.25
    assert quote["currency"] == "USD"
    assert quote["market_state"] == "REGULAR"
    assert quote["market_timestamp"] is not None
    assert quote["source"] == "yfinance"
    assert quote["retrieved_at"]
    assert ticker.history_calls == 0


def test_quote_falls_back_to_daily_history_when_info_is_incomplete():
    ticker = FakeTicker(
        info={},
        history=pd.DataFrame({"Close": [99.0, 102.0]}),
    )

    quote = get_yfinance_quote("RELIANCE.NS", ticker_factory=lambda _: ticker)

    assert quote["price"] == 102.0
    assert quote["previous_close"] == 99.0
    assert quote["change_amount"] == 3.0
    assert quote["change_percent"] == pytest.approx((3 / 99) * 100)
    assert quote["currency"] == "INR"
    assert ticker.history_calls == 1


def test_bare_crypto_aliases_map_to_yahoo_usd_pairs():
    from market_data import normalize_ticker

    assert normalize_ticker("BTC") == "BTC-USD"
    assert normalize_ticker("eth") == "ETH-USD"
    assert normalize_ticker("SOL") == "SOL-USD"
    assert normalize_ticker("DOGE") == "DOGE-USD"


def test_quote_rejects_invalid_ticker_before_calling_provider():
    def should_not_run(_symbol):
        raise AssertionError("Provider must not be called for an invalid symbol")

    with pytest.raises(InvalidTicker):
        get_yfinance_quote("AAPL/INVALID", ticker_factory=should_not_run)


def test_quote_fails_cleanly_when_provider_has_no_price():
    ticker = FakeTicker(
        info={"regularMarketPrice": math.nan},
        history=pd.DataFrame({"Close": []}),
    )

    with pytest.raises(QuoteUnavailable):
        get_yfinance_quote("AAPL", ticker_factory=lambda _: ticker)


def test_quote_handles_missing_previous_close():
    ticker = FakeTicker(info={"regularMarketPrice": 123.0})

    quote = get_yfinance_quote("BTC-USD", ticker_factory=lambda _: ticker)

    assert quote["price"] == 123.0
    assert quote["previous_close"] is None
    assert quote["change"] is None
    assert quote["change_percent"] is None
