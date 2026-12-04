"""Simple inventory management system."""


def load_inventory(filepath):
    inventory = {}
    with open(filepath) as f:
        for line in f:
            if not line.strip():
                continue
            parts = [part.strip() for part in line.strip().split(",")]
            name, quantity, price = parts[:3]
            category = parts[3] if len(parts) > 3 else None
            inventory[name] = {
                "quantity": int(quantity),
                "price": float(price),
                "category": category,
            }
    return inventory


def apply_discount(inventory, category, percent):
    for info in inventory.values():
        if info.get("category") == category:
            info["price"] *= 1 - percent / 100
    return inventory


def find_low_stock(inventory, threshold=5):
    low = []
    for name, info in inventory.items():
        if info["quantity"] < threshold:
            low.append(name)
    return low


def calculate_total_value(inventory):
    total = 0
    for info in inventory.values():
        total += info["quantity"] * info["price"]
    return round(total, 2)


def remove_items(inventory, to_remove):
    for item in to_remove:
        inventory.pop(item, None)
    return inventory


def merge_inventories(inv_a, inv_b):
    merged = {name: dict(info) for name, info in inv_a.items()}
    for name, info in inv_b.items():
        if name in merged:
            merged[name]["quantity"] += info["quantity"]
        else:
            merged[name] = dict(info)
    return merged


if __name__ == "__main__":
    inv = {
        "widget": {"quantity": 10, "price": 2.50, "category": "parts"},
        "gadget": {"quantity": 3, "price": 15.00, "category": "electronics"},
        "gizmo":  {"quantity": 0, "price": 8.75, "category": "parts"},
    }

    print("Total value:", calculate_total_value(inv))
    print("Low stock:", find_low_stock(inv))

    apply_discount(inv, "parts", 10)
    print("After discount:", inv)

    inv2 = {"widget": {"quantity": 5, "price": 2.50}, "bolt": {"quantity": 100, "price": 0.10}}
    combined = merge_inventories(inv, inv2)
    print("Merged:", combined)
    print("Original inv:", inv)

    remove_items(inv, ["gadget", "widget", "nonexistent"])
    print("After removal:", inv)
