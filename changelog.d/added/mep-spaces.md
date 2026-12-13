- **MEP spaces:** a Revit MEP model's spaces (`OST_MEPSpaces`) now come
  out as `IfcSpace`, with the number and name Revit stores for them, the
  storey of their base Level and their record box as the body. On
  Autodesk's `Snowdon Towers Sample HVAC.rvt` (Revit 2024) all 67 spaces
  are recovered, 66 with their number and name, every one on a storey.
