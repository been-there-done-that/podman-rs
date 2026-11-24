#!/usr/bin/env python3
"""Convert the Swagger 2.0 definitions from a Podman API specification into a
JSON Schema document that typify can turn into Rust types.

The conversion is deliberately small: it keeps the parts of Swagger 2.0 that
overlap with JSON Schema, drops Go-specific extensions, and removes formats
that would make typify depend on extra date/uuid crates.
"""

import argparse
import json
import sys

import yaml

KEPT = {
    "$ref",
    "additionalItems",
    "additionalProperties",
    "allOf",
    "anyOf",
    "default",
    "description",
    "enum",
    "exclusiveMaximum",
    "exclusiveMinimum",
    "format",
    "items",
    "maxItems",
    "maxLength",
    "maximum",
    "minItems",
    "minLength",
    "minimum",
    "multipleOf",
    "oneOf",
    "pattern",
    "properties",
    "required",
    "title",
    "type",
    "uniqueItems",
}

INTEGER_FORMATS = {"int32": "int32", "int64": "int64"}


def convert(schema):
    if not isinstance(schema, dict):
        return schema
    out = {}
    for key, value in schema.items():
        if key not in KEPT:
            continue
        if key in ("properties", "definitions"):
            out[key] = {name: convert(body) for name, body in value.items()}
        elif key in ("items", "additionalItems", "additionalProperties", "not"):
            out[key] = convert(value)
        elif key in ("allOf", "anyOf", "oneOf"):
            out[key] = [convert(entry) for entry in value]
        elif key == "format":
            if value in INTEGER_FORMATS:
                out[key] = value
        elif key == "type" and value == "file":
            out[key] = "string"
        else:
            out[key] = value
    if out.get("type") == "integer" and "format" in out:
        if out["format"] not in INTEGER_FORMATS.values():
            del out["format"]
    if out.get("type") == "string" and "format" in out:
        del out["format"]
    return out


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("spec", help="Swagger 2.0 YAML file")
    parser.add_argument("output", help="JSON Schema output file")
    args = parser.parse_args()
    with open(args.spec, encoding="utf-8") as stream:
        spec = yaml.safe_load(stream)
    definitions = spec.get("definitions", {})
    # Pure aliases would make typify generate two names for one type.
    definitions = {
        name: body
        for name, body in definitions.items()
        if not (
            isinstance(body, dict)
            and "$ref" in body
            and not (set(body) - {"$ref", "description", "title", "x-go-package"})
        )
    }
    schema = {
        "$schema": "http://json-schema.org/draft-07/schema#",
        "definitions": {
            name: convert(body) for name, body in definitions.items()
        },
    }
    with open(args.output, "w", encoding="utf-8") as stream:
        json.dump(schema, stream, indent=2, sort_keys=True)
        stream.write("\n")
    print(f"converted {len(definitions)} definitions to {args.output}", file=sys.stderr)


if __name__ == "__main__":
    main()
