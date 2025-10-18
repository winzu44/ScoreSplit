import React, { useState } from "react";
import { Provider } from "./ui/provider";
import { Button, HStack, Text, Input } from "@chakra-ui/react";
import { Table } from "@chakra-ui/react";
import { invoke } from "@tauri-apps/api/core";

const SplitViewer = () => {
  // define Splits Object from rust
  type Split = {
    num: number;
    name: string;
    personal_best_score: number;
  };

  const Splits = new Map<number, Split>();
  const split_array: Array<Split> = [];
  const [splitarray, setSplitArray] = useState<Split[]>([]);
  // recieve splits from rust and re-set to Splits object
  function get_splits(splits_from_rust: any) {
    const splits = splits_from_rust.current_splits;
    Object.keys(splits).forEach((key) => {
      let split: Split = {
        num: Number(key),
        name: splits[key].name,
        personal_best_score: splits[key].personal_best_score,
      };
      Splits.set(Number(key), split);

      console.log(key);
      console.log(split);
      split_array.push(split);
    });
    setSplitArray(split_array);
    // console.log(splitarray);
  }

  return (
    <Provider>
      <Button
        onClick={() =>
          invoke("json_test")
            .then((val) => get_splits(val))
            .catch((val) => console.log("err"))
        }
      >
        json
      </Button>
      <Table.Root
        size="md"
        colorPalette={"red"}
        striped={true}
        showColumnBorder={true}
        width={"640px"}
        variant={"outline"}
      >
        <Table.Header>
          <Table.Row>
            <Table.ColumnHeader>Number</Table.ColumnHeader>
            <Table.ColumnHeader>Name</Table.ColumnHeader>
            <Table.ColumnHeader>Personal Best Score</Table.ColumnHeader>
          </Table.Row>
        </Table.Header>
        <Table.Body>
          {splitarray.map((split, index) => (
            <Table.Row key={index}>
              <Table.Cell>{split.num}</Table.Cell>
              <Table.Cell>{split.name}</Table.Cell>
              <Table.Cell>{split.personal_best_score}</Table.Cell>
            </Table.Row>
          ))}
        </Table.Body>
      </Table.Root>
    </Provider>
  );
};

export default SplitViewer;
