"""Plotly visualizations for solved FinVision models."""
def plot_statements(solution, items=None, title="FinVision model outputs"):
    try: import plotly.express as px
    except ImportError as exc: raise ImportError("Install finvision-model[plot] for Plotly support") from exc
    frame=solution.to_pandas()
    selected=list(items) if items is not None else list(frame.columns)
    missing=set(selected)-set(frame.columns)
    if missing: raise KeyError(f"unknown model items: {sorted(missing)}")
    long=frame[selected].reset_index().melt(id_vars="period",var_name="line_item",value_name="value")
    return px.line(long,x="period",y="value",color="line_item",markers=True,title=title)

def plot_sensitivity(x_values, y_values, z_values, x_title="WACC", y_title="Terminal growth", title="DCF sensitivity"):
    try: import plotly.graph_objects as go
    except ImportError as exc: raise ImportError("Install finvision-model[plot] for Plotly support") from exc
    if len(z_values) != len(y_values) or any(len(row) != len(x_values) for row in z_values):
        raise ValueError("z_values must have shape (len(y_values), len(x_values))")
    fig=go.Figure(data=go.Heatmap(x=list(x_values),y=list(y_values),z=z_values,colorbar={"title":"Value"}))
    fig.update_layout(title=title,xaxis_title=x_title,yaxis_title=y_title)
    return fig
