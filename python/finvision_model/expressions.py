"""Typed helpers for the JSON-compatible expression DSL."""
def const(value): return {"op":"const","value":float(value)}
def ref(item, offset=0): return {"op":"ref","item":item,"offset":int(offset)}
def prev(item): return {"op":"prev","item":item}
def add(left,right): return {"op":"add","left":left,"right":right}
def sub(left,right): return {"op":"sub","left":left,"right":right}
def mul(left,right): return {"op":"mul","left":left,"right":right}
def div(left,right): return {"op":"div","left":left,"right":right}
def maximum(left,right): return {"op":"max","left":left,"right":right}
def minimum(left,right): return {"op":"min","left":left,"right":right}
def negate(value): return {"op":"neg","value":value}
def where(condition,then,otherwise): return {"op":"if","condition":condition,"then":then,"else":otherwise}
