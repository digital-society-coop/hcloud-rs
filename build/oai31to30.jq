.
| walk(
    if type == "object"
       and (.type | type) == "array"
       and (.type | map(select(. != "null")) | length) == 1
    then .type = (.type | map(select(. != "null")) | first)
         | .nullable = true
    else .
    end
  )
| .openapi = "3.0.0"
| walk(
    if type == "object"
      and (.assignee_type | type) == "object"
      and (.assignee_type.enum | type) == "array"
    then .assignee_type.enum |= . + ["load_balancer"]
    else .
    end
  )
| walk(
    if type == "object"
      and (.operationId == "delete_load_balancer")
    then .responses["200"] = .responses["201"]
    else .
    end
  )
