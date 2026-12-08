from pyvis.network import Network

with open("day7/input/relations.txt") as f:
	data = f.read().rstrip().split("\n")

coords = []
relations = []

for line in data:
	values = line.split(" ")
	if len(values) == 2:
		coords.append(values[0])
	else:
		relations.append((values[0], values[1], values[2]))

net = Network(directed=True, notebook=False)
net.inherit_edge_colors(False)

edge_colors = {
	"(O)": "green",
	"(B)": "blue",
	"(BO)": "red",
}

def node_color(node):
    if node in coords:
        return "yellow"
    if node == "X":
        return "pink"
    return "black"

for src, dst, rel in relations:
	net.add_node(src, color=node_color(src))
	net.add_node(dst, color=node_color(dst))
	if rel in edge_colors:
		net.add_edge(src, dst, color=edge_colors[rel])
	else:
		net.add_edge(src, dst)

net.show_buttons(filter_=["interaction"])
net.write_html("graph.html", notebook=False)