from datetime import date
import pytest
from finvision_model import ModelBuilder, Period, dcf, wacc
from finvision_model.expressions import const, ref, add, mul

@pytest.fixture
def periods():
    return [Period("FY2024",date(2024,1,1),date(2024,12,31),True),
            Period("FY2025",date(2025,1,1),date(2025,12,31),False)]

def test_rust_solver_and_dataframe(periods):
    model=(ModelBuilder(periods)
        .input("revenue_actual","assumption",[100.0,0.0])
        .input("growth","assumption",[0.0,0.10])
        .hybrid("revenue","income",[100.0,None],mul(ref("revenue", -1),add(const(1),ref("growth"))))
        .build())
    solution=model.solve()
    assert solution.series("revenue") == pytest.approx((100.0,110.0))
    frame=solution.to_pandas()
    assert list(frame.index)==["FY2024","FY2025"]
    assert frame.loc["FY2025","revenue"]==pytest.approx(110.0)

def test_dcf_and_wacc():
    result=dcf([10,12,14],[1,2,3],0.10,0.03,20,10)
    assert result.enterprise_value > result.equity_value
    assert result.per_share == pytest.approx(result.equity_value/10)
    assert wacc(60,40,0.12,0.06,0.25)==pytest.approx(0.09)

def test_invalid_wacc_rejected():
    with pytest.raises(ValueError): wacc(-1,0,0.1,0.05,0.2)
