


def get_top_three(ids: list[str]) -> list[tuple[str, int]]:
    if not ids:
        return []
    
    counting_list: list[tuple[str, int]] = []  # (id_, count)

    ids.sort()  # the counting loop requires a sorted list
    current_count = 0
    current_id = ids[0]

    for id_ in ids:
        if id_ == current_id:
            current_count += 1
        else:
            # id changed, commit current stats to list, then switch to new id
            counting_list.append((current_id, current_count))

            current_id = id_
            current_count = 1

    # append last id
    counting_list.append((current_id, current_count))

    # reverse sort by count
    counting_list.sort(key=lambda el: el[1], reverse=True)

    return counting_list[:3]

if __name__ == '__main__':
    from pathlib import Path
    with open(Path(__file__).parent / "./1_1_input.txt", mode="r") as f:
        ids = f.readlines()
    
    top_three = get_top_three(ids)
    product = 1
    for top in top_three:
        id_, count = top[0], top[1]
        print(f"id_: {id_} count: {count}")
        product *= int(id_)
    print(f"Product: {product}")